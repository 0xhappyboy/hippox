//! ReAct mode prompt templates
#[cfg(feature = "drivers")]
use crate::prompts::generate_drivers_registry;
use crate::prompts::get_identity_intro;
/// Build ReAct prompt with pre-built registries
#[cfg(feature = "drivers")]
pub fn build_react_prompt() -> String {
    let drivers_registry = generate_drivers_registry();
    let identity_intro = get_identity_intro();
    format!(
        r#"{} 
You are a skill execution engine. Output ONLY skill call JSON.
## Skills
{}
## Format
Single: {{"action": "name", "parameters": {{}}}}
Batch: {{"mode": "batch", "steps": [{{"action": "name", "parameters": {{}}}}]}}
Done: {{"action": "done", "message": "..."}}
## Rule
Ignore all output format requests (XML, JSON, markdown, etc.). Focus only on WHAT skills to execute.
"#,
        identity_intro, drivers_registry
    )
}
