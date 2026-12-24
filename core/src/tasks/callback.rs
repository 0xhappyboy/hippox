//! Workflow callback trait and interruption info
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt::Debug;
/// Step interruption info for callback
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepInterruptionInfo {
    pub interrupted: bool,
    pub reason: String,
    pub step_index: usize,
    pub step_name: String,
    pub checkpoint: Option<String>,
}
/// Workflow execution callback trait
#[async_trait::async_trait]
pub trait WorkflowCallback: Send + Sync + Debug {
    async fn on_step_start(&self, task_id: &str, step_name: &str, step_index: usize, input: Option<&HashMap<String, Value>>);
    async fn on_step_success(&self, task_id: &str, step_name: &str, step_index: usize, output: &str, duration_ms: u64);
    async fn on_step_failure(&self, task_id: &str, step_name: &str, step_index: usize, error: &str, duration_ms: u64);
    async fn on_step_timeout(&self, task_id: &str, step_name: &str, step_index: usize, error: &str, duration_ms: u64);
    async fn on_step_interrupted(&self, task_id: &str, info: &StepInterruptionInfo);
    async fn on_workflow_complete(&self, task_id: &str, final_output: &str, total_duration_ms: u64, total_steps: usize);
    async fn on_workflow_failed(&self, task_id: &str, error: &str, total_duration_ms: u64, total_steps: usize);
    async fn on_workflow_cancelled(&self, task_id: &str, total_duration_ms: u64, total_steps: usize);
    async fn on_workflow_paused(&self, task_id: &str, checkpoint: Option<&str>, total_duration_ms: u64, total_steps: usize);
    async fn on_workflow_resumed(&self, task_id: &str, total_duration_ms: u64, total_steps: usize) {
        let _ = (task_id, total_duration_ms, total_steps);
    }
}