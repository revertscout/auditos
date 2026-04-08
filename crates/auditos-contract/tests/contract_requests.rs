use auditos_contract::ValidateIrRequest;

#[test]
fn validate_ir_request_rejects_unknown_fields() {
    let json = r#"
    {
        "schema_version": "auditos.v1",
        "vuln_ir_path": "sample.json",
        "unknown": true
    }
    "#;

    let err = serde_json::from_str::<ValidateIrRequest>(json).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("unknown field `unknown`") || msg.contains("unknown field`"),
        "{msg}"
    );
}
