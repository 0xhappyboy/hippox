#[cfg(feature = "drivers")]
use crate::{DriverScheduler, WorkflowExecutor, WorkflowMode};
use serde::{Deserialize, Serialize};
#[cfg(feature = "drivers")]
use std::sync::Arc;
/// Intent analysis result from Step 1
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IntentAnalysisResult {
    pub categories: Vec<String>,
    pub clean_intent: String,
}
/// Workflow execution result from Step 2  
#[derive(Debug, Clone)]
pub struct WorkflowExecResult {
    /// The standard JSON output from workflow
    pub json_output: String,
    /// Original user input
    pub original_input: String,
}
/// Format result from Step 3
#[derive(Debug, Clone)]
pub struct FormatResult {
    /// Final output after format conversion
    pub final_output: String,
    /// Whether conversion was performed
    pub was_converted: bool,
}
/// Pipeline trait - defines the three steps of execution
#[async_trait::async_trait]
pub trait Pipeline: Send + Sync {
    /// Step 1: Analyze user intent into driver categories
    ///
    /// `model` - Optional model id override forwarded to the LLM call.
    #[cfg(feature = "drivers")]
    async fn intent_analysis(
        &self,
        scheduler: &DriverScheduler,
        input: &str,
        task_id: &str,
        model: Option<&str>,
        options: langhub::chat::LLMOptions,
    ) -> anyhow::Result<IntentAnalysisResult>;
    /// Step 2: Core workflow execution
    ///
    /// `model` - Optional model id override forwarded to the LLM call.
    #[cfg(feature = "drivers")]
    async fn workflow_execution(
        &self,
        mode: WorkflowMode,
        executor: &WorkflowExecutor,
        scheduler: &DriverScheduler,
        input: &str,
        disabled_drivers: Option<&[String]>,
        model: Option<&str>,
        options: langhub::chat::LLMOptions,
    ) -> WorkflowExecResult;
    /// Step 3: Format conversion based on user's structure requirements
    ///
    /// `model` - Optional model id override forwarded to the LLM call.
    #[cfg(feature = "drivers")]
    async fn response_formatting(
        &self,
        scheduler: &DriverScheduler,
        original_input: &str,
        json_output: &str,
        task_id: &str,
        model: Option<&str>,
        options: langhub::chat::LLMOptions,
    ) -> FormatResult;
}
