//! Registry generation for drivers and instances
use crate::get_config;
#[cfg(feature = "drivers")]
use hippox_drivers::{
    get_all_categorys, get_all_drivers, get_driver_by_name, get_drivers_by_category, get_drivers_by_category_list, get_registry, list_drivers_names,
};
#[cfg(feature = "drivers")]
use serde_json::{Value, json};
/// Generate drivers registry (atomic drivers metadata)
#[cfg(feature = "drivers")]
pub fn generate_drivers_registry() -> String {
    let drivers = get_all_drivers();
    let registry: Vec<serde_json::Value> = drivers
        .iter()
        .map(|driver| {
            serde_json::json!({
                "name": driver.name(),
                "description": driver.description(),
                "category": driver.category().name(),
                "parameters": driver.parameters(),
                "example_call": driver.example_call(),
                "example_output": driver.example_output(),
            })
        })
        .collect();
    serde_json::to_string_pretty(&registry).unwrap_or_else(|_| "[]".to_string())
}
/// Generate filtered drivers registry by categories
#[cfg(feature = "drivers")]
pub fn generate_drivers_registry_by_categories(categories: &[String], disabled: Option<&[String]>) -> String {
    if categories.is_empty() {
        return "[]".to_string();
    }
    let drivers = get_drivers_by_category_list(categories);
    let disabled_set: std::collections::HashSet<&str> = disabled.unwrap_or(&[]).iter().map(|s| s.as_str()).collect();
    let filtered_drivers: Vec<_> = drivers.iter().filter(|driver| !disabled_set.contains(driver.name())).collect();
    let registry: Vec<serde_json::Value> = filtered_drivers
        .iter()
        .map(|driver| {
            serde_json::json!({
                "name": driver.name(),
                "description": driver.description(),
                "category": driver.category(),
                "parameters": driver.parameters(),
                "example_call": driver.example_call(),
                "example_output": driver.example_output(),
            })
        })
        .collect();
    serde_json::to_string_pretty(&registry).unwrap_or_else(|_| "[]".to_string())
}
/// Generate minimal drivers registry (only name, desc, category) - for ultra-low token usage
#[cfg(feature = "drivers")]
pub fn generate_minimal_drivers_registry() -> String {
    let drivers = get_all_drivers();
    let registry: Vec<serde_json::Value> = drivers
        .iter()
        .map(|driver| {
            serde_json::json!({
                "name": driver.name(),
                "desc": driver.description(),
                "category": driver.category().name(),
            })
        })
        .collect();
    serde_json::to_string_pretty(&registry).unwrap_or_else(|_| "[]".to_string())
}
/// Generate filtered minimal drivers registry by categories
#[cfg(feature = "drivers")]
pub fn generate_minimal_drivers_registry_by_categories(categories: &[String], disabled: Option<&[String]>) -> String {
    if categories.is_empty() {
        return "[]".to_string();
    }
    let drivers = get_drivers_by_category_list(categories);
    let disabled_set: std::collections::HashSet<&str> = disabled.unwrap_or(&[]).iter().map(|s| s.as_str()).collect();
    let filtered_drivers: Vec<_> = drivers.iter().filter(|driver| !disabled_set.contains(driver.name())).collect();
    let registry: Vec<serde_json::Value> = filtered_drivers
        .iter()
        .map(|driver| {
            serde_json::json!({
                "name": driver.name(),
                "desc": driver.description(),
                "category": driver.category(),
            })
        })
        .collect();
    serde_json::to_string_pretty(&registry).unwrap_or_else(|_| "[]".to_string())
}
#[cfg(feature = "drivers")]
pub fn get_all_categories() -> Vec<String> {
    get_all_categorys()
}
#[cfg(all(test, feature = "drivers"))]
mod tests {
    use super::*;
    use crate::prompts::build_intent_parser_prompt;
    #[test]
    fn test_get_all_categories() {
        let prompts = build_intent_parser_prompt("test");
        println!("prompts {:?}", prompts);
    }
}
