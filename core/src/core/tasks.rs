//! Internal task implementations for Hippox core
#[cfg(feature = "drivers")]
use crate::driver_scheduler::DriverScheduler;
use crate::pipeline::{Pipeline, SystemPipeline, WorkflowExecResult, needs_format_conversion};
use crate::t;
use crate::tasks::{ExecutableTask, TaskStateUpdater, WorkflowCallback};
#[cfg(feature = "drivers")]
use crate::workflow::{WorkflowExecutionResult, WorkflowExecutor};
#[cfg(feature = "drivers")]
use hippox_drivers::DriverCallback;
use langhub::types::ChatMessage;
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Instant;
#[cfg(feature = "drivers")]
#[derive(Debug)]
pub(crate) struct NaturalLanguageTask {
    input: String,
    workflow_executor: WorkflowExecutor,
    scheduler: DriverScheduler,
    /// Mandatory model id forwarded to every LLM call of this task.
    model: String,
    workflow_callback: Option<Arc<dyn WorkflowCallback>>,
    driver_callback: Option<Arc<dyn DriverCallback>>,
    disabled_drivers: Option<Vec<String>>,
    options: langhub::chat::LLMOptions,
}
#[cfg(feature = "drivers")]
impl NaturalLanguageTask {
    pub(crate) fn new(
        input: String,
        workflow_executor: WorkflowExecutor,
        scheduler: DriverScheduler,
        model: String,
        workflow_callback: Option<Arc<dyn WorkflowCallback>>,
        driver_callback: Option<Arc<dyn DriverCallback>>,
        disabled_drivers: Option<Vec<&str>>,
        options: langhub::chat::LLMOptions,
    ) -> Self {
        Self {
            input,
            workflow_executor,
            scheduler,
            model,
            workflow_callback,
            driver_callback,
            disabled_drivers: disabled_drivers.map(|v| v.into_iter().map(String::from).collect()),
            options: options,
        }
    }
    pub(crate) fn disabled_drivers(&self) -> Option<&[String]> {
        self.disabled_drivers.as_deref()
    }
}
#[cfg(feature = "drivers")]
impl ExecutableTask for NaturalLanguageTask {
    fn execute(&self, state_updater: TaskStateUpdater) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        let workflow_callback = self.workflow_callback.clone();
        let driver_callback = self.driver_callback.clone();
        let input = self.input.clone();
        let mut workflow_executor = self.workflow_executor.clone();
        let scheduler = self.scheduler.clone();
        // Forward the mandatory model id down the pipeline.
        let model = self.model.clone();
        let task_id = state_updater.task_id().to_string();
        let overall_start = Instant::now();
        let pipeline = SystemPipeline::new();
        let disabled_drivers = self.disabled_drivers.clone();
        Box::pin(async move {
            let intent_result = match pipeline.intent_analysis(&scheduler, &input, &task_id, Some(model.as_str()), self.options.clone()).await {
                Ok(result) => result,
                Err(e) => {
                    log::warn!("Intent analysis failed: {}, using raw input", e);
                    crate::pipeline::IntentAnalysisResult { categories: vec![], clean_intent: input.clone() }
                }
            };
            let clean_intent = &intent_result.clean_intent;
            let categories = &intent_result.categories;
            let mut executor_with_callback = workflow_executor.clone();
            if let Some(ref cb) = workflow_callback {
                executor_with_callback = executor_with_callback.with_workflow_callback(cb.clone());
            }
            if let Some(cb) = driver_callback {
                executor_with_callback = executor_with_callback.with_driver_callback(cb);
            }
            executor_with_callback = executor_with_callback.with_task_id(task_id.clone());
            let result = pipeline
                .execute_workflow(
                    &scheduler,
                    &executor_with_callback,
                    clean_intent,
                    categories,
                    disabled_drivers.as_deref(),
                    Some(model.as_str()),
                    self.options.clone(),
                )
                .await;
            let total_duration = overall_start.elapsed().as_millis() as u64;
            let total_steps = 0;
            let (display_output, raw_json) = match &result {
                WorkflowExecutionResult::Completed(output) => (output.clone(), output.clone()),
                WorkflowExecutionResult::CompletedWithRaw { display, raw_json } => (display.clone(), raw_json.clone()),
                WorkflowExecutionResult::Paused { partial_output, .. } => (partial_output.clone(), String::new()),
                WorkflowExecutionResult::Cancelled { .. } => (String::new(), String::new()),
                WorkflowExecutionResult::Failed { error, .. } => (error.clone(), String::new()),
            };
            let final_output = if needs_format_conversion(&input) {
                let format_result =
                    pipeline.response_formatting(&scheduler, &input, &raw_json, &task_id, Some(model.as_str()), self.options.clone()).await;
                format_result.final_output
            } else {
                display_output
            };
            match result {
                WorkflowExecutionResult::Completed(_) | WorkflowExecutionResult::CompletedWithRaw { .. } => {
                    state_updater.update_workflow_complete(&final_output).await;
                    if let Some(ref cb) = workflow_callback {
                        cb.on_workflow_complete(&task_id, &final_output, total_duration, total_steps).await;
                    }
                }
                WorkflowExecutionResult::Paused { .. } => {
                    log::info!("Task {} was paused", task_id);
                }
                WorkflowExecutionResult::Cancelled { .. } => {
                    log::info!("Task {} was cancelled", task_id);
                }
                WorkflowExecutionResult::Failed { error, .. } => {
                    state_updater.update_workflow_failed(&error).await;
                    if let Some(ref cb) = workflow_callback {
                        cb.on_workflow_failed(&task_id, &error, total_duration, total_steps).await;
                    }
                }
            }
        })
    }
    fn task_type(&self) -> &str {
        "natural_language"
    }
    fn input(&self) -> &str {
        &self.input
    }
    fn get_workflow_callback(&self) -> Option<Arc<dyn WorkflowCallback>> {
        self.workflow_callback.clone()
    }
    fn get_driver_callback(&self) -> Option<Arc<dyn DriverCallback>> {
        self.driver_callback.clone()
    }
}
pub(crate) struct PureNaturalLanguageTask {
    input: String,
    llm: langhub::ChatLLMClient,
    model: String,
    workflow_callback: Option<Arc<dyn WorkflowCallback>>,
    options: langhub::chat::LLMOptions,
}
impl PureNaturalLanguageTask {
    pub(crate) fn new(
        input: String,
        llm: langhub::ChatLLMClient,
        model: String,
        workflow_callback: Option<Arc<dyn WorkflowCallback>>,
        options: langhub::chat::LLMOptions,
    ) -> Self {
        Self { input, llm, model, workflow_callback, options }
    }
}
impl std::fmt::Debug for PureNaturalLanguageTask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PureNaturalLanguageTask").field("input", &self.input).field("model", &self.model).field("llm", &"<ChatLLMClient>").finish()
    }
}
impl ExecutableTask for PureNaturalLanguageTask {
    fn execute(&self, state_updater: TaskStateUpdater) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        let workflow_callback = self.workflow_callback.clone();
        let input = self.input.clone();
        let llm = self.llm.clone();
        let model = self.model.clone();
        let task_id = state_updater.task_id().to_string();
        let overall_start = Instant::now();
        Box::pin(async move {
            let result = llm.chat_with_options(vec![ChatMessage::user(&input)], self.options.clone(), Some(model.as_str())).await;
            let total_duration = overall_start.elapsed().as_millis() as u64;
            match result {
                Ok(response) => {
                    let usage = response.extract_usage();
                    let output = response.text;
                    if let Some(usage) = usage {
                        state_updater.add_token_usage_global(usage.prompt_tokens as u64, usage.completion_tokens as u64).await;
                    }
                    state_updater.update_workflow_complete(&output).await;
                    if let Some(ref cb) = workflow_callback {
                        cb.on_workflow_complete(&task_id, &output, total_duration, 0).await;
                    }
                }
                Err(e) => {
                    let error_msg = format!("Pure conversation failed: {}", e);
                    state_updater.update_workflow_failed(&error_msg).await;
                    if let Some(ref cb) = workflow_callback {
                        cb.on_workflow_failed(&task_id, &error_msg, total_duration, 0).await;
                    }
                }
            }
        })
    }
    fn task_type(&self) -> &str {
        "pure_conversation"
    }
    fn input(&self) -> &str {
        &self.input
    }
    fn get_workflow_callback(&self) -> Option<Arc<dyn WorkflowCallback>> {
        self.workflow_callback.clone()
    }
    #[cfg(feature = "drivers")]
    fn get_driver_callback(&self) -> Option<Arc<dyn DriverCallback>> {
        None
    }
}
