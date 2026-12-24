/// Driver execution scheduler module
///
/// # Key Responsibilities
/// - Generating driver registry prompts for LLM
/// - Selecting appropriate drivers based on user input
/// - Executing drivers with parameters
/// - Falling back to general chat when no driver matches
#[cfg(feature = "drivers")]
use crate::{HippoxStringResult, t};
#[cfg(feature = "drivers")]
use futures::future::ok;
#[cfg(feature = "drivers")]
use hippox_drivers::{
    DriverCallback, DriverContext, DriverError, DriverResult, generate_driver_registry_table_json_str, get_driver_by_name, has_driver,
    list_drivers_names,
};
#[cfg(feature = "drivers")]
use langhub::ChatLLMClient;
#[cfg(feature = "drivers")]
use langhub::chat::LLMResult;
#[cfg(feature = "drivers")]
use langhub::types::{ChatMessage, LangHubError};
#[cfg(feature = "drivers")]
use serde_json::Value;
#[cfg(feature = "drivers")]
use std::collections::HashMap;
#[cfg(feature = "drivers")]
use std::fmt;
/// Driver execution scheduler
///
/// Manages the lifecycle of driver execution including:
/// - Driver selection (trigger-based or LLM-driven)
/// - Driver execution with parameter passing
/// - Fallback chat handling
#[cfg(feature = "drivers")]
#[derive(Clone)]
pub struct DriverScheduler {
    /// Language model client for LLM interactions
    llm: ChatLLMClient,
}
#[cfg(feature = "drivers")]
impl fmt::Debug for DriverScheduler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.debug_struct("DriverScheduler").field("llm", &"<LLMClient>").finish();
    }
}
#[cfg(feature = "drivers")]
impl DriverScheduler {
    /// Create a new DriverScheduler instance
    ///
    /// # Arguments
    /// * `llm` - Language model client for making LLM API calls
    pub fn new(llm: ChatLLMClient) -> Self {
        log::debug!("Creating new DriverScheduler instance");
        return Self { llm };
    }
    /// Generate a comprehensive prompt with all driver metadata from registry
    ///
    /// # Returns
    /// A formatted string containing the driver registry in JSON format
    pub fn get_drivers_prompt(&self) -> String {
        log::debug!("Generating drivers prompt");
        let registry_json = generate_driver_registry_table_json_str();
        let prompt = format!("## Available Drivers (JSON Registry)\n{}", registry_json);
        log::info!("Drivers prompt generated, length: {}", prompt.len());
        return prompt;
    }
    /// Select a driver based on user input
    ///
    /// # Arguments
    /// * `user_input` - The user's input text
    /// * `model` - Optional model id override for this selection call.
    ///
    /// # Returns
    /// Some(driver_name) if a driver is selected, None otherwise
    pub async fn select_driver(&self, user_input: &str, model: Option<&str>, options: langhub::chat::LLMOptions) -> anyhow::Result<Option<String>> {
        log::debug!("Selecting driver for input: {}", user_input);
        let driver_names = list_drivers_names();
        if driver_names.is_empty() {
            log::info!("No drivers available in registry");
            return Ok(None);
        }
        log::info!("Found {} drivers in registry", driver_names.len());
        let drivers_prompt = self.get_drivers_prompt();
        let select_prompt = format!(
            "{}\n\nAvailable drivers:\n{}\n\nUser input: {}\n\nRespond with ONLY the driver name, or 'none' if no driver matches.\n",
            t!("prompt.select_driver_header"),
            drivers_prompt,
            user_input
        );
        log::debug!("Sending driver selection prompt to LLM");
        // Forward the caller-provided model override.
        let messages = vec![ChatMessage::user(&select_prompt)];
        let response = self.chat_with_options(messages, options, model).await?;
        let driver_name = response.trim();
        log::debug!("LLM response for driver selection: '{}'", driver_name);
        if driver_name == "none" || driver_name.is_empty() {
            log::info!("No driver selected by LLM");
            return Ok(None);
        } else if has_driver(driver_name) {
            log::info!("Driver selected: {}", driver_name);
            return Ok(Some(driver_name.to_string()));
        } else {
            log::warn!("Driver '{}' not found in registry", driver_name);
            return Ok(None);
        }
    }
    /// Execute a driver by name with user input as the parameter
    ///
    /// # Arguments
    /// * `driver_name` - Name of the driver to execute
    /// * `user_input` - User input to pass as the "input" parameter
    /// * `conversation_history` - Previous conversation context (unused in this method)
    ///
    /// # Returns
    /// The driver execution result as a string
    pub async fn execute(
        &self,
        driver_name: &str,
        user_input: &str,
        conversation_history: &str,
        driver_callback: Option<&dyn DriverCallback>,
        driver_context: Option<&DriverContext>,
    ) -> anyhow::Result<String> {
        log::debug!("Executing driver: {}, input: {}, history_len: {}", driver_name, user_input, conversation_history.len());
        println!("{}", t!("driver.executing", driver_name));
        let driver = get_driver_by_name(driver_name).ok_or_else(|| anyhow::anyhow!("Driver not found: {}", driver_name))?;
        let mut parameters = HashMap::new();
        parameters.insert("input".to_string(), Value::String(user_input.to_string()));
        log::info!("Driver {} execution started with parameters: {:?}", driver_name, parameters.keys());
        // Convert DriverResult to anyhow::Result
        let result = driver.execute(&parameters, driver_callback, driver_context).await.map_err(|e| anyhow::anyhow!("{}", e))?;
        log::info!("Driver {} execution completed successfully", driver_name);
        return Ok(result);
    }
    /// Execute a driver with explicit parameters
    ///
    /// # Arguments
    /// * `driver_name` - Name of the driver to execute
    /// * `user_input` - Original user input (for logging)
    /// * `parameters` - HashMap of driver-specific parameters
    /// * `conversation_history` - Previous conversation context (unused)
    ///
    /// # Returns
    /// The driver execution result as a string
    pub async fn execute_with_parameters(
        &self,
        driver_name: &str,
        user_input: &str,
        parameters: &HashMap<String, Value>,
        conversation_history: &str,
        driver_callback: Option<&dyn DriverCallback>,
        driver_context: Option<&DriverContext>,
    ) -> anyhow::Result<String> {
        log::debug!("Executing driver with parameters: {}, input: {}, history_len: {}", driver_name, user_input, conversation_history.len());
        println!("{}", t!("driver.executing", driver_name));
        let driver = get_driver_by_name(driver_name).ok_or_else(|| anyhow::anyhow!("Driver not found: {}", driver_name))?;
        log::info!("Driver {} execution with {} parameters", driver_name, parameters.len());
        // Convert DriverResult to anyhow::Result
        let result = driver.execute(parameters, driver_callback, driver_context).await.map_err(|e| anyhow::anyhow!("{}", e))?;
        log::info!("Driver {} execution with parameters completed successfully", driver_name);
        return Ok(result);
    }
    /// Execute a driver with chat messages as context
    ///
    /// Extracts the last user message from the chat history and passes
    /// it as the "input" parameter to the driver.
    ///
    /// # Arguments
    /// * `driver_name` - Name of the driver to execute
    /// * `messages` - Vector of chat messages
    ///
    /// # Returns
    /// The driver execution result as a HippoxStringResult
    pub async fn execute_with_messages(
        &self,
        driver_name: &str,
        messages: Vec<ChatMessage>,
        driver_callback: Option<&dyn DriverCallback>,
        driver_context: Option<&DriverContext>,
    ) -> HippoxStringResult {
        log::debug!("Executing driver with messages: {}, messages_count: {}", driver_name, messages.len());
        // Get the driver from registry
        let driver = match get_driver_by_name(driver_name) {
            Some(d) => {
                log::info!("Driver '{}' found in registry", driver_name);
                d
            }
            None => {
                let err_msg = format!("Driver not found: {}", driver_name);
                log::warn!("{}", err_msg);
                return HippoxStringResult::system_error(err_msg);
            }
        };
        let mut parameters = HashMap::new();
        // Extract content from the last user message
        let mut input_found = false;
        for msg in messages.iter().rev() {
            if msg.role == "user" {
                parameters.insert("input".to_string(), Value::String(msg.content.clone()));
                input_found = true;
                log::debug!("Found user message with content length: {}", msg.content.len());
                break;
            }
        }
        if !input_found {
            let err_msg = "No user message found in conversation history".to_string();
            log::warn!("{}", err_msg);
            return HippoxStringResult::system_error(err_msg);
        }
        log::info!("Driver {} execution with {} parameters from messages", driver_name, parameters.len());
        // Execute the driver
        match driver.execute(&parameters, driver_callback, driver_context).await {
            Ok(result) => {
                log::info!("Driver {} executed successfully with messages", driver_name);
                return HippoxStringResult::ok(result);
            }
            Err(e) => {
                let err_msg = format!("Driver execution failed: {}", e);
                log::warn!("{}", err_msg);
                return HippoxStringResult::system_error(err_msg);
            }
        }
    }
    /// Fallback chat when no driver matches
    ///
    /// Provides a natural conversation response when the user's request
    /// doesn't match any available driver.
    ///
    /// # Arguments
    /// * `user_input` - The user's input text
    /// * `model` - Optional model id override for this fallback call.
    ///
    /// # Returns
    /// A natural language response from the LLM
    pub async fn fallback_chat(&self, user_input: &str, model: Option<&str>, options: langhub::chat::LLMOptions) -> anyhow::Result<String> {
        log::debug!("Falling back to chat for input: {}", user_input);
        let prompt = format!(
            "{}\n\nYou are a helpful assistant. No specific driver matched the user's request.\n\nUser input: {}\n\nProvide a helpful, natural response to the user.\n",
            t!("prompt.fallback"),
            user_input
        );
        log::info!("Fallback chat prompt length: {}", prompt.len());
        // Forward the caller-provided model override.
        let messages = vec![ChatMessage::user(&prompt)];
        let result = self.chat_with_options(messages, options, model).await?;
        log::info!("Fallback chat response generated, length: {}", result.len());
        return Ok(result);
    }
    /// Fallback chat with conversation history
    ///
    /// Similar to fallback_chat but includes previous conversation context
    /// for more coherent responses.
    ///
    /// # Arguments
    /// * `user_input` - The user's input text
    /// * `conversation_history` - Previous conversation context
    /// * `model` - Optional model id override for this fallback call.
    ///
    /// # Returns
    /// A natural language response considering the conversation history
    pub async fn fallback_chat_with_history(
        &self,
        user_input: &str,
        conversation_history: &str,
        model: Option<&str>,
        options: langhub::chat::LLMOptions,
    ) -> anyhow::Result<String> {
        log::debug!("Falling back to chat with history, input: {}, history_len: {}", user_input, conversation_history.len());
        let prompt = format!(
            "{}\n\nYou are a helpful assistant. No specific driver matched the user's request.\n\nPrevious conversation:\n{}\n\nUser input: {}\n\nProvide a helpful, natural response considering the conversation history.\n",
            t!("prompt.fallback"),
            conversation_history,
            user_input
        );
        log::info!("Fallback chat with history prompt length: {}", prompt.len());
        // Forward the caller-provided model override.
        let messages = vec![ChatMessage::user(&prompt)];
        let result = self.chat_with_options(messages, options, model).await?;
        log::info!("Fallback chat with history response generated, length: {}", result.len());
        return Ok(result);
    }
    /// List all available drivers with emoji icons
    ///
    /// # Returns
    /// A formatted string listing all drivers with their emoji categories
    pub fn list_drivers(&self) -> String {
        log::debug!("Listing all available drivers");
        let drivers = list_drivers_names();
        if drivers.is_empty() {
            log::info!("No drivers available");
            return t!("driver.no_drivers_available").to_string();
        }
        log::info!("Found {} drivers to list", drivers.len());
        let mut result = String::new();
        for name in drivers {
            if let Some(driver) = get_driver_by_name(&name) {
                let category = driver.category();
                let emoji = category.icon();
                result.push_str(&format!("   {} - **{}**: {}\n", emoji, name, driver.description()));
            }
        }
        log::debug!("Drivers list generated, length: {}", result.len());
        return result;
    }
    /// Get all available driver names
    ///
    /// # Returns
    /// A vector of driver names
    pub fn get_driver_names(&self) -> Vec<String> {
        log::debug!("Getting all driver names");
        let names = list_drivers_names();
        log::info!("Retrieved {} driver names", names.len());
        return names;
    }
    /// Check if any drivers are available
    ///
    /// # Returns
    /// true if at least one driver is registered, false otherwise
    pub fn has_drivers(&self) -> bool {
        let has = !list_drivers_names().is_empty();
        log::debug!("Has drivers: {}", has);
        return has;
    }
    /// Get a reference to the LLM client
    ///
    /// # Returns
    /// Reference to the internal ChatLLMClient
    fn get_llm(&self) -> &ChatLLMClient {
        return &self.llm;
    }
    /// Chat with LLM and return raw LLMResult
    ///
    /// `model` - Optional model id override. When `None`, the provider uses
    /// its configured default model.
    pub async fn chat_raw(
        &self,
        messages: Vec<ChatMessage>,
        model: Option<&str>,
        options: langhub::chat::LLMOptions,
    ) -> anyhow::Result<LLMResult, LangHubError> {
        log::debug!("Chat raw with {} messages", messages.len());
        let result = self.llm.chat_with_options(messages, options, model).await?;
        log::info!("Chat raw completed, response length: {}", result.text.len());
        return Ok(result);
    }
    /// Generate and return raw LLMResult (with token info, no task tracking)
    pub async fn generate_raw(&self, prompt: &str) -> anyhow::Result<LLMResult, LangHubError> {
        log::debug!("Generate raw with prompt length: {}", prompt.len());
        let result = self.llm.generate(prompt).await?;
        log::info!("Generate raw completed, response length: {}", result.text.len());
        return Ok(result);
    }
    /// Generate a response from LLM
    ///
    /// `model` - Optional model id override. When `None`, the provider uses
    /// its configured default model.
    pub async fn generate(&self, prompt: &str, model: Option<&str>, options: langhub::chat::LLMOptions) -> anyhow::Result<String> {
        log::debug!("Generate with prompt length: {}", prompt.len());
        let messages = vec![ChatMessage::user(prompt)];
        let result = self.chat_with_options(messages, options, model).await?;
        log::info!("Generate completed, response length: {}", result.len());
        return Ok(result);
    }
    /// Chat with LLM (no token tracking)
    ///
    /// `model` - Optional model id override. When `None`, the provider uses
    /// its configured default model.
    pub async fn chat(&self, messages: Vec<ChatMessage>, model: Option<&str>) -> anyhow::Result<String> {
        log::debug!("Chat with {} messages", messages.len());
        let result = self.llm.chat(messages, model).await?;
        log::info!("Chat completed, response length: {}", result.text.len());
        return Ok(result.text);
    }
    /// Chat with LLM using explicit LLMOptions (no token tracking).
    ///
    /// Forwards `options` (e.g. a larger `max_tokens`) straight to the
    /// provider, so long outputs are not truncated.
    ///
    /// # Arguments
    ///
    /// * `messages` - Conversation history to send to the model.
    /// * `options`  - Generation options (`max_tokens`, `temperature`,
    ///   `top_p`, `stop_sequences`, `response_format`, ...). `None`
    ///   fields fall back to the provider's own defaults.
    /// * `model`    - Optional model id override; `None` uses the
    ///   provider's configured default.
    ///
    /// # Returns
    ///
    /// The generated text, or an `anyhow::Error` on failure.
    pub async fn chat_with_options(
        &self,
        messages: Vec<ChatMessage>,
        options: langhub::chat::LLMOptions,
        model: Option<&str>,
    ) -> anyhow::Result<String> {
        log::debug!("Chat with options ({} messages, max_tokens={:?})", messages.len(), options.max_tokens);
        let result = self.llm.chat_with_options(messages, options, model).await?;
        log::info!("Chat with options completed, response length: {}", result.text.len());
        return Ok(result.text);
    }
    /// Generate with task tracking for token usage
    ///
    /// `model` - Optional model id override. When `None`, the provider uses
    /// its configured default model.
    pub async fn generate_with_task(
        &self,
        prompt: &str,
        task_id: &str,
        model: Option<&str>,
        options: langhub::chat::LLMOptions,
    ) -> anyhow::Result<String> {
        log::debug!("Generate with task: {}, prompt length: {}", task_id, prompt.len());
        let messages = vec![ChatMessage::user(prompt)];
        let result = self.llm.chat_with_options(messages, options, model).await?;
        if let Some(usage) = result.extract_usage() {
            if let Some(updater) = crate::tasks::get_state_updater(task_id).await {
                updater.add_token_usage_global(usage.prompt_tokens as u64, usage.completion_tokens as u64).await;
                log::info!("Token usage updated for task {}: prompt={}, completion={}", task_id, usage.prompt_tokens, usage.completion_tokens);
            }
        }
        log::info!("Generate with task completed, response length: {}", result.text.len());
        return Ok(result.text);
    }
    /// Chat with LLM with token tracking for a specific task
    ///
    /// `model` - Optional model id override. When `None`, the provider uses
    /// its configured default model.
    pub async fn chat_with_task(
        &self,
        messages: Vec<ChatMessage>,
        task_id: &str,
        model: Option<&str>,
        options: langhub::chat::LLMOptions,
    ) -> anyhow::Result<String> {
        log::debug!("Chat with task: {}, messages_count: {}", task_id, messages.len());
        let result = self.llm.chat_with_options(messages, options, model).await?;
        if let Some(usage) = result.extract_usage() {
            if let Some(updater) = crate::tasks::get_state_updater(task_id).await {
                updater.add_token_usage_global(usage.prompt_tokens as u64, usage.completion_tokens as u64).await;
                log::info!("Token usage updated for task {}: prompt={}, completion={}", task_id, usage.prompt_tokens, usage.completion_tokens);
            }
        }
        log::info!("Chat with task completed, response length: {}", result.text.len());
        return Ok(result.text);
    }
}
#[cfg(all(test, feature = "drivers"))]
mod driver_scheduler_test {
    use super::*;
    use langhub::{ChatLLMClient, chat::ChatModelProvider};
    /// Create a test scheduler with OpenAI provider
    fn create_test_scheduler() -> DriverScheduler {
        let llm = ChatLLMClient::new_with_key(ChatModelProvider::OpenAI, Some("test-api-key".to_string()), None).unwrap();
        return DriverScheduler::new(llm);
    }
    #[test]
    fn test_list_drivers() {
        let scheduler = create_test_scheduler();
        let list = scheduler.list_drivers();
        println!("Drivers List: {:?}", list);
        // Registry should have at least helloworld driver
        assert!(list.contains("helloworld"));
    }
    #[test]
    fn test_get_driver_names() {
        let scheduler = create_test_scheduler();
        let names = scheduler.get_driver_names();
        assert!(names.contains(&"helloworld".to_string()));
        assert!(names.contains(&"calculator".to_string()));
        assert!(names.contains(&"file_read".to_string()));
    }
    #[test]
    fn test_has_drivers() {
        let scheduler = create_test_scheduler();
        assert!(scheduler.has_drivers());
    }
    #[test]
    fn test_get_drivers_prompt() {
        let scheduler = create_test_scheduler();
        let prompt = scheduler.get_drivers_prompt();
        assert!(prompt.contains("Available Drivers"));
        assert!(prompt.contains("helloworld"));
        assert!(prompt.contains("calculator"));
    }
    #[tokio::test]
    async fn test_select_driver_with_trigger() {
        let scheduler = create_test_scheduler();
        // This test requires actual LLM call, so we skip it in normal test runs
        // Use integration tests for actual LLM calls
        let result = scheduler.select_driver("calculate 2+3", None, langhub::chat::LLMOptions::default()).await;
        assert!(result.is_ok());
    }
}
