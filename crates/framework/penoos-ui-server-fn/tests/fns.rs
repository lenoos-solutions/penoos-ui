//! Server functions called in-process: registration, checks, typed calls, and error mapping.

use std::sync::{Arc, Mutex};

use penoos_ui_json::{Decode, DecodeError, Encode, Value, parse};
use penoos_ui_server_fn::{RegisterError, Request, ServerFnError, ServerFns};

fn call(fns: &ServerFns, name: &str, body: &str) -> (u16, String) {
    let request = Request::new("POST", &format!("/_fn/{name}"))
        .header("content-type", "application/json")
        .header("host", "app.test")
        .body(body.as_bytes());
    let response = fns.handle(&request);
    (response.status, String::from_utf8(response.body).unwrap())
}

struct Greet {
    name: String,
}

impl Decode for Greet {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        Ok(Self {
            name: value.decode_field("name")?,
        })
    }
}

struct Greeting(String);

impl Encode for Greeting {
    fn encode(&self) -> Value {
        Value::object([("text", Value::String(self.0.clone()))])
    }
}

fn app() -> ServerFns {
    let mut fns = ServerFns::new();
    fns.register("echo", |_, input| Ok(input.clone())).unwrap();
    fns.register_typed("greet", |_, input: Greet| {
        Ok(Greeting(format!("hello {}", input.name)))
    })
    .unwrap();
    fns.register("denied", |_, _| {
        Err(ServerFnError::Forbidden("not yours".into()))
    })
    .unwrap();
    fns.register("anon", |_, _| Err(ServerFnError::Unauthorized))
        .unwrap();
    fns.register("missing", |_, _| {
        Err(ServerFnError::NotFound("no such post".into()))
    })
    .unwrap();
    fns.register("bad", |_, _| {
        Err(ServerFnError::BadRequest("n must be positive".into()))
    })
    .unwrap();
    fns.register("boom", |_, _| {
        Err(ServerFnError::Internal(
            "db password=hunter2 refused".into(),
        ))
    })
    .unwrap();
    fns.register("panic", |_, _| panic!("secret internal detail"))
        .unwrap();
    fns
}

#[test]
fn a_call_returns_ok_with_the_handlers_value() {
    let (status, body) = call(&app(), "echo", r#"{"a":[1,2]}"#);
    assert_eq!((status, body.as_str()), (200, r#"{"ok":{"a":[1,2]}}"#));
}

#[test]
fn typed_functions_decode_the_input_and_encode_the_output() {
    let (status, body) = call(&app(), "greet", r#"{"name":"Ada"}"#);
    assert_eq!(
        (status, body.as_str()),
        (200, r#"{"ok":{"text":"hello Ada"}}"#)
    );

    let (status, body) = call(&app(), "greet", r#"{"nom":"Ada"}"#);
    assert_eq!(status, 400);
    assert!(
        body.contains("bad_request") && body.contains("$.name"),
        "{body}"
    );
}

#[test]
fn handler_errors_map_to_statuses_and_stable_codes() {
    let fns = app();
    for (name, status, code) in [
        ("denied", 403, "forbidden"),
        ("anon", 401, "unauthorized"),
        ("missing", 404, "not_found"),
        ("bad", 400, "bad_request"),
    ] {
        let (got, body) = call(&fns, name, "null");
        assert_eq!(got, status, "{name}");
        let parsed = parse(&body).unwrap();
        let error = parsed.get("error").unwrap();
        assert_eq!(error.get("code").and_then(Value::as_str), Some(code));
    }
}

#[test]
fn internal_errors_and_panics_never_leak_details_but_are_logged() {
    let logged = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&logged);
    let mut fns = app().logger(move |line| sink.lock().unwrap().push(line.to_owned()));
    fns.register("late", |_, _| {
        Err(ServerFnError::Internal("disk full".into()))
    })
    .unwrap();

    for name in ["boom", "panic", "late"] {
        let (status, body) = call(&fns, name, "null");
        assert_eq!(status, 500, "{name}");
        assert!(!body.contains("hunter2") && !body.contains("secret") && !body.contains("disk"));
        assert!(body.contains("something went wrong"));
    }
    let log = logged.lock().unwrap().join("\n");
    assert!(log.contains("hunter2") && log.contains("panicked") && log.contains("disk full"));
}

#[test]
fn only_post_with_json_is_accepted() {
    let fns = app();
    let get = fns.handle(&Request::new("GET", "/_fn/echo"));
    assert_eq!(get.status, 405);
    assert_eq!(get.get("allow"), Some("POST"));

    let form = Request::new("POST", "/_fn/echo")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(b"a=1");
    assert_eq!(fns.handle(&form).status, 415);

    let no_type = Request::new("POST", "/_fn/echo").body(b"{}");
    assert_eq!(fns.handle(&no_type).status, 415);

    let with_charset = Request::new("POST", "/_fn/echo")
        .header("Content-Type", "Application/JSON; charset=utf-8")
        .body(b"{}");
    assert_eq!(fns.handle(&with_charset).status, 200);
}

#[test]
fn cross_origin_requests_are_refused() {
    let fns = app();
    let base = || {
        Request::new("POST", "/_fn/echo")
            .header("content-type", "application/json")
            .header("host", "app.test")
            .body(b"{}")
    };
    assert_eq!(
        fns.handle(&base().header("origin", "http://app.test"))
            .status,
        200
    );
    assert_eq!(
        fns.handle(&base().header("origin", "https://app.test"))
            .status,
        200
    );
    assert_eq!(
        fns.handle(&base().header("origin", "https://evil.test"))
            .status,
        403
    );
    assert_eq!(fns.handle(&base().header("origin", "null")).status, 403);
    assert_eq!(
        fns.handle(&base().header("origin", "http://app.test.evil.test"))
            .status,
        403
    );
    assert_eq!(
        fns.handle(&base().header("sec-fetch-site", "cross-site"))
            .status,
        403
    );
    assert_eq!(
        fns.handle(&base().header("sec-fetch-site", "same-site"))
            .status,
        403
    );
    assert_eq!(
        fns.handle(&base().header("sec-fetch-site", "same-origin"))
            .status,
        200
    );
    assert_eq!(
        fns.handle(&base().header("sec-fetch-site", "none")).status,
        200
    );
}

#[test]
fn bad_json_unknown_names_and_deep_nesting_are_refused() {
    let fns = app();
    assert_eq!(call(&fns, "echo", "{not json").0, 400);
    assert_eq!(call(&fns, "echo", "").0, 400);
    assert_eq!(call(&fns, "nope", "{}").0, 404);
    let deep = format!("{}{}", "[".repeat(5000), "]".repeat(5000));
    assert_eq!(call(&fns, "echo", &deep).0, 400);
    let request = Request::new("POST", "/_fn/echo")
        .header("content-type", "application/json")
        .body(&[0xff, 0xfe]);
    assert_eq!(fns.handle(&request).status, 400);
}

#[test]
fn error_messages_are_json_escaped() {
    let mut fns = ServerFns::new();
    fns.register("x", |_, _| {
        Err(ServerFnError::BadRequest("\"</script>\n".into()))
    })
    .unwrap();
    let (_, body) = call(&fns, "x", "{}");
    let parsed = parse(&body).expect("the error body is valid JSON");
    let message = parsed
        .get("error")
        .unwrap()
        .get("message")
        .unwrap()
        .as_str()
        .unwrap();
    assert_eq!(message, "\"</script>\n");
}

#[test]
fn names_are_validated_and_unique_and_the_prefix_is_configurable() {
    let mut fns = ServerFns::new().prefix("api/rpc/");
    fns.register("a.b-c_1", |_, _| Ok(Value::Null)).unwrap();
    assert_eq!(
        fns.register("a.b-c_1", |_, _| Ok(Value::Null)),
        Err(RegisterError::Duplicate("a.b-c_1".into()))
    );
    for bad in ["", "Upper", "a b", "a/b", "../x", "a?b"] {
        assert_eq!(
            fns.register(bad, |_, _| Ok(Value::Null)),
            Err(RegisterError::BadName(bad.into()))
        );
    }
    assert!(fns.owns("/api/rpc/a.b-c_1"));
    assert!(fns.owns("/api/rpc"));
    assert!(!fns.owns("/api/rpcx"));
    assert!(!fns.owns("/_fn/a"));

    let request = Request::new("POST", "/api/rpc/a.b-c_1")
        .header("content-type", "application/json")
        .body(b"{}");
    assert_eq!(fns.handle(&request).status, 200);
}

#[test]
fn handlers_can_read_request_headers() {
    let mut fns = ServerFns::new();
    fns.register("whoami", |ctx, _| match ctx.request.get("authorization") {
        Some("Bearer ada") => Ok(Value::String("ada".into())),
        _ => Err(ServerFnError::Unauthorized),
    })
    .unwrap();
    let anon = Request::new("POST", "/_fn/whoami")
        .header("content-type", "application/json")
        .body(b"{}");
    assert_eq!(fns.handle(&anon).status, 401);
    assert_eq!(
        fns.handle(&anon.clone().header("authorization", "Bearer ada"))
            .status,
        200
    );
}

#[test]
fn a_server_function_enforces_the_policy_and_refuses_actions_without_a_rule() {
    use penoos_ui_acl::{Decision, Policy, Subject};

    let policy = Policy::new().rule("post.delete", |s| Decision::allow_if(s.has_role("admin")));
    let mut fns = ServerFns::new();
    let p = policy.clone();
    fns.register("delete_post", move |ctx, _| {
        // The subject comes from the request, never from the body the client controls.
        let subject = match ctx.request.get("authorization") {
            Some("Bearer admin") => Subject::new("1").role("admin"),
            Some("Bearer user") => Subject::new("2"),
            _ => return Err(ServerFnError::Unauthorized),
        };
        p.require(&subject, "post.delete", None)?;
        Ok(Value::Bool(true))
    })
    .unwrap();
    let p = policy;
    fns.register("unguarded", move |_, _| {
        p.require(&Subject::new("1").role("admin"), "post.archive", None)?;
        Ok(Value::Null)
    })
    .unwrap();

    let call = |name: &str, auth: Option<&str>| {
        let mut request = Request::new("POST", &format!("/_fn/{name}"))
            .header("content-type", "application/json")
            .body(br#"{"role":"admin"}"#);
        if let Some(auth) = auth {
            request = request.header("authorization", auth);
        }
        let response = fns.handle(&request);
        (response.status, String::from_utf8(response.body).unwrap())
    };
    assert_eq!(call("delete_post", Some("Bearer admin")).0, 200);
    assert_eq!(call("delete_post", None).0, 401);
    let (status, body) = call("delete_post", Some("Bearer user"));
    assert_eq!(status, 403);
    assert!(body.contains("forbidden") && body.contains("post.delete"));
    assert_eq!(
        call("unguarded", None).0,
        403,
        "an action with no rule is refused"
    );
}
