//! Plan-And-Execute mode prompt templates
#[cfg(feature = "drivers")]
use crate::prompts::generate_drivers_registry;
use crate::prompts::get_identity_intro;
#[cfg(feature = "drivers")]
pub fn build_plan_prompt(input: &str) -> String {
    let drivers_registry = generate_drivers_registry();
    let identity_intro = get_identity_intro();
    format!(
        r#"{} 
[SKILLS]
{}
[FORMAT]
{{"mode": "plan", "plan": {{"steps": [{{"id": "s1", "action": "name", "parameters": {{}}, "output_as": "r1"}}]}}}}
If no skills: {{"mode": "done", "message": "..."}}
[USER]
{}
"#,
        identity_intro, drivers_registry, input
    )
}
