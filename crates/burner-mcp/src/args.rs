use burner_core::GateId;
use serde_json::Value;

pub fn str_arg(args: &Value, key: &str) -> String {
    args[key].as_str().unwrap_or_default().to_string()
}

pub fn opt_str(args: &Value, key: &str) -> Option<String> {
    args[key]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
}

pub fn list_arg(args: &Value, key: &str) -> Vec<String> {
    args[key]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub fn gate_arg(args: &Value) -> Result<GateId, String> {
    GateId::parse(&str_arg(args, "gate"))
        .ok_or_else(|| format!("unknown gate {:?}; expected G0-G15", args["gate"]))
}

pub fn opt_gate_arg(args: &Value) -> Result<Option<GateId>, String> {
    opt_str(args, "gate")
        .map(|g| GateId::parse(&g).ok_or_else(|| format!("unknown gate {g}")))
        .transpose()
}

pub fn input<T: serde::de::DeserializeOwned>(args: &Value) -> Result<T, String> {
    serde_json::from_value(args.clone()).map_err(|err| format!("invalid arguments: {err}"))
}
