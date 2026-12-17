//! The bodies of `gil_open` and `gil_close` on the MCP wire are objects of string fields.
//!
//! ```text
//! wire   {"contract": {"objective": "…", "next_action": "…", "done_when": "…"}}
//!        {"report":   {"execution": "…", "result": "…", "evidence_files": "evidence/a.md\nevidence/b.md"}}
//! Core   the same fields as Report text — one grammar, one parser, one stored form
//! ```
//!
//! The Core keeps its text grammar; this module is the only translation, in both directions. A
//! string body is refused here with one sentence: there is one form on the wire, never two. Field
//! names are the Report's own (dotted names such as `next_direction.action` are keys as they
//! stand); a value with several lines is a string with line breaks.
use rmcp::model::Tool;
use serde_json::{Map, Value, json};

/// The tool and its body field.
const BODIES: &[(&str, &str)] = &[("gil_open", "contract"), ("gil_close", "report")];

fn field_of(tool: &str) -> Option<&'static str> {
    BODIES.iter().find(|(name, _)| *name == tool).map(|(_, field)| *field)
}

/// A name the Report grammar can carry on one line.
fn name_ok(name: &str) -> bool {
    !name.is_empty() && !name.contains(char::is_whitespace) && !name.contains(':')
}

/// Fields whose value is a list of paths or references, one per line, never points.
const LINE_LISTS: &[&str] = &["evidence_files", "basis_refs", "exploration_checklist"];

/// A list value as the Report stores it: a list of one is that value, a list of paths or
/// references is one per line, and any other list is points (`- `), one short fact each.
fn list_text(name: &str, items: &[Value]) -> Result<String, String> {
    let items: Vec<&str> = items.iter().map(Value::as_str).collect::<Option<_>>().ok_or_else(|| format!("the list in '{name}' holds strings only"))?;
    match items.as_slice() {
        [] => Err(format!("the list in '{name}' holds at least one string")),
        [one] => Ok(one.trim().to_owned()),
        _ if LINE_LISTS.contains(&name) => Ok(items.iter().map(|item| item.trim()).collect::<Vec<_>>().join("\n")),
        _ => Ok(items.iter().map(|item| format!("- {}", item.trim())).collect::<Vec<_>>().join("\n")),
    }
}

/// The Report text of an object of string fields. Every value is written as a block, so nothing
/// in a value — a colon, a leading space, a lone `|` — can be read as grammar.
pub(crate) fn to_text(fields: &Map<String, Value>) -> Result<String, String> {
    let mut text = String::new();
    for (name, value) in fields {
        // A boolean answer (an Analysis's problem_solved, for one) is written as its word.
        let word = value.as_bool().map(|answer| if answer { "true".to_owned() } else { "false".to_owned() });
        let listed = match value.as_array() { Some(items) => Some(list_text(name, items)?), None => None };
        // visuals is an argument of an image report beside report, never a Report field.
        if name == "visuals" { return Err("'visuals' is not a Report field; a project that keeps no images sends no visuals: leave it out and send the same report".into()) }
        let Some(value) = word.or(listed).or(value.as_str().map(str::to_owned)) else { return Err(format!("'{name}' is not a string, a list of strings or a boolean")) };
        if !name_ok(name) { return Err("a field name has no space and no colon".into()) }
        // Space around a value is not content in the Report grammar; a block's first line also sets its width.
        let value = value.trim();
        if value.contains('\n') || value.is_empty() || value == "|" {
            text.push_str(&format!("{name}: |\n"));
            for line in value.split('\n') { text.push_str(&format!("  {line}\n")); }
        } else {
            text.push_str(&format!("{name}: {value}\n"));
        }
    }
    Ok(text)
}

/// The object form of a Report text the Core produced (a skeleton, a close report to resend).
/// Text that is not a Report stays a string: the caller shows it as it is.
pub(crate) fn to_object(text: &str) -> Value {
    match crate::Report::parse(text) {
        Ok(report) => Value::Object(report.field_names().map(|name| (name.to_owned(), json!(report.get(name).unwrap_or_default()))).collect()),
        Err(_) => json!(text),
    }
}

/// `self` written as a field of the report. The Report would keep it as one more field and the self
/// update would be lost without a word: agents did this in 10 closes of the benchmark runs
/// 49300871992 and 49326581963, and the receipt said there was nothing short-term (2026-12-15).
fn self_in_report() -> String {
    if cfg!(feature = "self-model") {
        "gil_close: 'self' is not a Report field. The self update is gil_close's own argument beside report: \
         send the same call with that text moved out of report, {\"project_root\": \"…\", \"report\": {…}, \"self\": \"new: […]\"}. \
         A Cycle or Chain Report takes no self: leave it out there. This call was not executed and nothing was closed.".into()
    } else {
        "gil_close: 'self' is not a Report field, and this GIL keeps no self: leave it out and send the same report. \
         This call was not executed and nothing was closed.".into()
    }
}

/// Turns the object body of this call into the text the Core reads. `Err` is the wire refusal.
pub(super) fn accept(tool: &str, input: &mut Value) -> Result<(), String> {
    let Some(field) = field_of(tool) else { return Ok(()) };
    let Some(body) = input.get(field) else { return Ok(()) };
    let shape = match field {
        "contract" => "{\"objective\": \"…\", \"next_action\": \"…\", \"done_when\": \"…\"}",
        _ => "{\"<field>\": \"<value>\", …} with the fields of the current step's Report",
    };
    let wrong = |why: &str| format!("{tool}: '{field}' is an object of string fields, for example {shape}. {why} This call was not executed and nothing was {}. Send the same content as an object.",
        if tool == "gil_open" { "opened" } else { "closed" });
    if let Value::Object(fields) = body && field == "report" && fields.keys().any(|name| name.trim().eq_ignore_ascii_case("self")) {
        return Err(self_in_report());
    }
    if field == "report" && body.get("next_direction").is_some_and(Value::is_object) {
        return Err(r#"gil_close: use literal dotted keys inside report, e.g. {"next_direction.action":"…","next_direction.reason":"…"}. Keep the other fields and use the values allowed by the current Report. Do not nest next_direction or replace the dots with underscores. This call was not executed and nothing was closed."#.into());
    }
    let text = match body {
        Value::Object(fields) => to_text(fields).map_err(|why| wrong(&format!("Here {why}.")))?,
        Value::String(_) => return Err(wrong("A single text with `name: value` lines is not accepted.")),
        _ => return Err(wrong("")),
    };
    input[field] = json!(text);
    Ok(())
}

/// The catalog as a client sees it: the two bodies are objects. Validation and dispatch keep the
/// internal catalog, which they read after `accept` turned the body into text.
pub(super) fn present(tools: &[Tool]) -> Vec<Tool> {
    tools.iter().map(|tool| {
        let Some(field) = field_of(tool.name.as_ref()) else { return tool.clone() };
        let mut wire = serde_json::to_value(tool).expect("tool");
        if wire["inputSchema"]["properties"].get(field).is_none() { return tool.clone() }
        // The tool's own description spoke of a string body; the wire has one form.
        if let Some(description) = wire["description"].as_str().map(|text| text.replace(" STRING", " OBJECT")) {
            wire["description"] = json!(description);
        }
        let property = wire["inputSchema"]["properties"].get_mut(field).expect("checked above");
        *property = match field {
            "contract" => json!({"type":"object", "additionalProperties":{"type":"string"},
                "description":"The action contract of the step to open, as an object of string fields: {\"objective\": \"…\", \"next_action\": \"…\", \"done_when\": \"…\"}. For kind experiment in an exploration Chain it is the requirement link object gil_plan_read.experiment_link shows. Never one text with `name: value` lines. GIL validates the fields."}),
            _ => json!({"type":"object", "additionalProperties":{"anyOf":[{"type":"string"},{"type":"boolean"},{"type":"array","items":{"type":"string"},"minItems":1}]},
                "description":"The Report of the step or Cycle to close, as an object of fields named as the current close contract names them (gil_help topic close, or the skeleton a refusal shows). Write it as points, not prose: a field that says several things is a list of short strings, one fact each, stored as a `- ` list (a list of paths or references such as evidence_files stays one per line); a field with one thing is one short string; a field that asks for true or false takes a JSON boolean. For example {\"result\": [\"geomean 155x on 5 isomorphic pairs\", \"below the 5000x threshold\"], \"evidence_files\": [\"evidence/a.md\", \"evidence/b.md\"], \"verdict\": \"failure\"}. A dotted name such as next_direction.action is a key as it stands. Never one text with `name: value` lines."}),
        };
        serde_json::from_value(wire).expect("tool")
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_reads_back_as_the_same_fields_whatever_its_values_hold() {
        let fields = json!({"objective":"keep: the colon", "next_action":" leading space", "done_when":"first\n\n  third: line\n", "next_direction.action":"|", "empty":""});
        let text = to_text(fields.as_object().unwrap()).unwrap();
        let report = crate::Report::parse(&text).unwrap();
        assert_eq!(report.get("objective"), Some("keep: the colon"));
        assert_eq!(report.get("next_action"), Some("leading space"), "space around a value is not content");
        assert_eq!(report.get("done_when"), Some("first\n\n  third: line"));
        assert_eq!(report.get("next_direction.action"), Some("|"));
        assert_eq!(report.get("empty"), Some(""));
        assert_eq!(to_object(&text)["objective"], "keep: the colon");
    }

    /// A field may be a list: one short fact per string. Reports ran to paragraphs and a third of
    /// the time went to writing them (2026-11-30); a list asks for points, not prose.
    #[test]
    fn a_list_value_is_written_as_points_and_a_list_of_paths_as_lines() {
        let fields = json!({"interpretation":["the cache halves the time", "one input is still slow"], "verdict":["success"],
            "evidence_files":["evidence/a.md", "evidence/b.md"], "basis_refs":["step:C1/S1", "step:C1/S2"]});
        let report = crate::Report::parse(&to_text(fields.as_object().unwrap()).unwrap()).unwrap();
        assert_eq!(report.get("interpretation"), Some("- the cache halves the time\n- one input is still slow"));
        assert_eq!(report.get("verdict"), Some("success"), "a list of one is that value");
        assert_eq!(report.get("evidence_files"), Some("evidence/a.md\nevidence/b.md"), "paths stay one per line");
        assert_eq!(report.get("basis_refs"), Some("step:C1/S1\nstep:C1/S2"));
        for bad in [json!({"a":[]}), json!({"a":[1]}), json!({"a":[["x"]]})] {
            assert!(to_text(bad.as_object().unwrap()).is_err(), "{bad}");
        }
    }

    #[test]
    fn nested_direction_refusal_shows_literal_keys_without_echoing_values() {
        let mut input = json!({"report":{"next_direction":{"action":"close_cycle","reason":"private words"}}});
        let original = input.clone();
        let message = accept("gil_close", &mut input).unwrap_err();
        assert!(message.contains("\"next_direction.action\"") && message.contains("\"next_direction.reason\""), "{message}");
        assert!(message.contains("nothing was closed") && !message.contains("private words"));
        assert_eq!(input, original);
        input["report"] = json!({"next_direction.action":"close_cycle","next_direction.reason":"ready"});
        accept("gil_close", &mut input).unwrap();
        let report = crate::Report::parse(input["report"].as_str().unwrap()).unwrap();
        assert_eq!(report.get("next_direction.action"), Some("close_cycle"));
        assert_eq!(report.get("next_direction.reason"), Some("ready"));
    }

    /// A refused value names its field; visuals inside a report is not a Report field at all
    /// (an agent moved it to the top level next and was refused again, 2026-11-30).
    #[test]
    fn a_refused_value_names_its_field() {
        let said = to_text(json!({"result":"ok", "count":3}).as_object().unwrap()).unwrap_err();
        assert!(said.contains("'count'"), "{said}");
        let said = to_text(json!({"result":"ok", "visuals":{"uses":[]}}).as_object().unwrap()).unwrap_err();
        assert!(said.contains("'visuals'") && said.contains("leave it out"), "{said}");
    }

    /// `self` inside the report is refused with where it belongs; it was kept as a Report field and
    /// the self update was lost (2026-12-15). A contract is not a report and is not checked here.
    #[test]
    fn self_inside_a_report_is_refused_and_names_its_own_argument() {
        for name in ["self", "Self", " self "] {
            let mut input = json!({"project_root":"/p", "report":{"verdict":"success", name: "new: [{kind: memory}]"}});
            let said = accept("gil_close", &mut input).unwrap_err();
            assert!(said.contains("'self' is not a Report field") && said.contains("nothing was closed"), "{said}");
            assert!(!said.contains("kind: memory"), "the body is not echoed: {said}");
            if cfg!(feature = "self-model") { assert!(said.contains("\"self\":"), "{said}") } else { assert!(said.contains("keeps no self"), "{said}") }
            assert!(input["report"].is_object(), "nothing was translated");
        }
        let mut ok = json!({"project_root":"/p", "report":{"verdict":"success", "self_check":"ran"}, "self":"manage: {promote: [memory:M1]}"});
        accept("gil_close", &mut ok).unwrap();
        let mut contract = json!({"project_root":"/p", "contract":{"objective":"o", "next_action":"n", "done_when":"d", "self":"x"}});
        accept("gil_open", &mut contract).unwrap();
    }

    #[test]
    fn a_text_body_and_a_bad_name_are_refused_without_echoing_the_body() {
        let mut text = json!({"project_root":"/p", "contract":"objective: private words\n done_when: x\n"});
        let said = accept("gil_open", &mut text).unwrap_err();
        assert!(said.contains("object of string fields") && said.contains("nothing was opened") && !said.contains("private words"), "{said}");
        for bad in [json!({"a b":"x"}), json!({"a:":"x"}), json!({"":"x"}), json!({"a":1}), json!({"a":{"b":"c"}})] {
            let mut input = json!({"project_root":"/p", "report":bad});
            assert!(accept("gil_close", &mut input).unwrap_err().contains("nothing was closed"));
        }
        let mut ok = json!({"project_root":"/p", "report":{"verdict":"success", "problem_solved":true, "success_condition_met":false}});
        accept("gil_close", &mut ok).unwrap();
        assert_eq!(ok["report"], "problem_solved: true\nsuccess_condition_met: false\nverdict: success\n", "a boolean is written as its word");
        let mut other = json!({"project_root":"/p", "draft":"untouched"});
        accept("gil_plan_propose", &mut other).unwrap();
        assert_eq!(other["draft"], "untouched");
    }
}
