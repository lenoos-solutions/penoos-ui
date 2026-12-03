//! The reactive layer: the subject signal, async rules, caching, stale answers, the `can`
//! directive, and the route guard.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use penoos_ui_acl::{
    Access, Acl, Decision, NoResource, Policy, Resource, Spawner, Subject, access_guard,
    provide_acl,
};
use penoos_ui_macros::view;
use penoos_ui_platform::fake::FakeClock;
use penoos_ui_reactive::{Scope, Signal, effect};
use penoos_ui_router::{MemoryHistory, Outcome, RouteSpec, RouteTable, Router};
use penoos_ui_runtime::Executor;
use penoos_ui_view::mount;
use penoos_ui_view::testing::RecordingRenderer;

#[derive(Clone)]
struct Post {
    id: u32,
    team: &'static str,
}

impl Resource for Post {
    fn kind(&self) -> &str {
        "post"
    }

    fn id(&self) -> String {
        self.id.to_string()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A future that finishes when the test says so, to control the order of events.
#[derive(Clone, Default)]
struct Gate(Rc<RefCell<GateState>>);

#[derive(Default)]
struct GateState {
    decision: Option<Decision>,
    waker: Option<Waker>,
}

impl Gate {
    fn open(&self, decision: Decision) {
        let mut state = self.0.borrow_mut();
        state.decision = Some(decision);
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
    }

    fn wait(&self) -> impl Future<Output = Decision> + 'static + use<> {
        struct Wait(Gate);
        impl Future for Wait {
            type Output = Decision;
            fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Decision> {
                let mut state = (self.0).0.borrow_mut();
                match state.decision {
                    Some(decision) => Poll::Ready(decision),
                    None => {
                        state.waker = Some(cx.waker().clone());
                        Poll::Pending
                    }
                }
            }
        }
        Wait(self.clone())
    }
}

struct Harness {
    acl: Acl,
    executor: Rc<RefCell<Executor>>,
    clock: Rc<FakeClock>,
}

impl Harness {
    fn new(policy: Policy) -> Self {
        let executor = Rc::new(RefCell::new(Executor::new()));
        let clock = Rc::new(FakeClock::new(0.0));
        let queue = Rc::clone(&executor);
        let spawner: Spawner = Rc::new(move |future| queue.borrow_mut().spawn(future));
        Self {
            acl: Acl::new(policy, Rc::clone(&clock) as Rc<_>, spawner),
            executor,
            clock,
        }
    }

    fn settle(&self) {
        self.executor.borrow_mut().run_until_idle();
    }
}

fn post(id: u32) -> Post {
    Post { id, team: "core" }
}

fn editor_policy() -> Policy {
    Policy::new()
        .rule("post.read", |s| Decision::allow_if(!s.is_anonymous()))
        .rule("post.delete", |s| Decision::allow_if(s.has_role("admin")))
}

#[test]
fn sync_rules_decide_at_once_and_follow_the_subject() {
    let h = Harness::new(editor_policy());
    assert_eq!(h.acl.check("post.read", None), Access::Deny, "signed out");

    h.acl.set_subject(Some(Subject::new("ada")));
    assert_eq!(h.acl.check("post.read", None), Access::Allow);
    assert_eq!(h.acl.check("post.delete", None), Access::Deny);
    assert_eq!(h.acl.check("unknown", None), Access::Deny);

    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let acl = h.acl.clone();
    effect(move || sink.borrow_mut().push(acl.can("post.delete", None)));
    h.acl.set_subject(Some(Subject::new("ada").role("admin")));
    h.acl.set_subject(None);
    assert_eq!(
        *seen.borrow(),
        [false, true, false],
        "effects follow the subject"
    );
}

#[test]
fn an_async_rule_is_pending_then_decided_and_cached() {
    let h = Harness::new(Policy::new());
    let gate = Gate::default();
    let asked = Rc::new(Cell::new(0));
    let (g, a) = (gate.clone(), Rc::clone(&asked));
    h.acl.async_rule("post.moderate", move |_s, _p: Post| {
        a.set(a.get() + 1);
        g.wait()
    });
    h.acl.set_subject(Some(Subject::new("ada")));
    let p = post(1);

    assert_eq!(h.acl.check("post.moderate", Some(&p)), Access::Pending);
    assert_eq!(h.acl.check("post.moderate", Some(&p)), Access::Pending);
    h.settle();
    assert_eq!(asked.get(), 1, "one check runs, however often it is read");

    gate.open(Decision::Allow);
    h.settle();
    assert_eq!(h.acl.check("post.moderate", Some(&p)), Access::Allow);
    h.acl.check("post.moderate", Some(&p));
    assert_eq!(asked.get(), 1, "the answer is cached");

    // Another resource is its own question.
    assert_eq!(
        h.acl.check("post.moderate", Some(&post(2))),
        Access::Pending
    );
}

#[test]
fn readers_are_notified_when_the_async_answer_arrives() {
    let h = Harness::new(Policy::new());
    let gate = Gate::default();
    let g = gate.clone();
    h.acl.async_rule("x", move |_, _: Post| g.wait());
    h.acl.set_subject(Some(Subject::new("a")));

    let seen = Rc::new(RefCell::new(Vec::new()));
    let (sink, acl) = (Rc::clone(&seen), h.acl.clone());
    effect(move || sink.borrow_mut().push(acl.check("x", Some(&post(1)))));
    h.settle();
    gate.open(Decision::Deny);
    h.settle();
    assert_eq!(*seen.borrow(), [Access::Pending, Access::Deny]);
}

#[test]
fn an_answer_for_an_old_subject_is_dropped() {
    let h = Harness::new(Policy::new());
    let gate = Gate::default();
    let g = gate.clone();
    h.acl.async_rule("x", move |_, _: Post| g.wait());
    h.acl.set_subject(Some(Subject::new("ada")));
    let p = post(1);
    assert_eq!(h.acl.check("x", Some(&p)), Access::Pending);
    h.settle();

    h.acl.set_subject(Some(Subject::new("grace")));
    gate.open(Decision::Allow);
    h.settle();

    // The stale `Allow` must not become grace's answer: the check starts again.
    let gate2 = Gate::default();
    let g2 = gate2.clone();
    h.acl.async_rule("y", move |_, _: Post| g2.wait());
    assert_eq!(h.acl.check("x", Some(&p)), Access::Pending);
}

#[test]
fn invalidate_forgets_one_entry_and_its_inflight_check() {
    let h = Harness::new(Policy::new());
    let asked = Rc::new(Cell::new(0));
    let a = Rc::clone(&asked);
    h.acl.async_rule("x", move |_, _: Post| {
        a.set(a.get() + 1);
        async { Decision::Allow }
    });
    h.acl.set_subject(Some(Subject::new("a")));
    let p = post(1);
    h.acl.check("x", Some(&p));
    h.settle();
    assert_eq!(h.acl.check("x", Some(&p)), Access::Allow);

    h.acl.invalidate("x", Some(&p));
    assert_eq!(h.acl.check("x", Some(&p)), Access::Pending);
    h.settle();
    assert_eq!(asked.get(), 2);
    assert_eq!(h.acl.check("x", Some(&p)), Access::Allow);
}

#[test]
fn cached_decisions_expire_after_the_ttl() {
    let h = Harness::new(Policy::new());
    h.acl.set_ttl_ms(1_000.0);
    let asked = Rc::new(Cell::new(0));
    let a = Rc::clone(&asked);
    h.acl.async_rule("x", move |_, _: Post| {
        a.set(a.get() + 1);
        async { Decision::Allow }
    });
    h.acl.set_subject(Some(Subject::new("a")));
    let p = post(1);
    h.acl.check("x", Some(&p));
    h.settle();
    h.clock.advance(999.0);
    assert_eq!(h.acl.check("x", Some(&p)), Access::Allow);
    h.clock.advance(2.0);
    assert_eq!(
        h.acl.check("x", Some(&p)),
        Access::Pending,
        "expired, so it asks again"
    );
    h.settle();
    assert_eq!(asked.get(), 2);
}

#[test]
fn sync_rules_win_and_a_deny_in_async_rules_denies() {
    let policy = Policy::new().rule_for("x", |_, p: &Post| Decision::allow_if(p.team == "core"));
    let h = Harness::new(policy);
    h.acl.async_rule("x", |_, _: Post| async { Decision::Deny });
    h.acl
        .async_rule("y", |_, _: Post| async { Decision::Allow });
    h.acl.async_rule("y", |_, _: Post| async { Decision::Deny });
    h.acl.set_subject(Some(Subject::new("a")));

    assert_eq!(
        h.acl.check("x", Some(&post(1))),
        Access::Allow,
        "no async run when sync allows"
    );
    let other = Post {
        id: 2,
        team: "other",
    };
    assert_eq!(h.acl.check("x", Some(&other)), Access::Pending);
    h.settle();
    assert_eq!(h.acl.check("x", Some(&other)), Access::Deny);

    h.acl.check("y", Some(&post(1)));
    h.settle();
    assert_eq!(
        h.acl.check("y", Some(&post(1))),
        Access::Deny,
        "one deny among allows denies"
    );
    // An async rule for another resource type does not apply.
    assert_eq!(h.acl.check("y", Some(&NoResource)), Access::Deny);
}

fn render<R: penoos_ui_view::Renderer>(
    r: &penoos_ui_view::Shared<R>,
    view: impl FnOnce(&penoos_ui_view::Shared<R>) -> R::Node,
) -> R::Node {
    view(r)
}

#[test]
fn can_hides_and_disables_by_the_decision_and_never_enables_early() {
    let h = Harness::new(editor_policy());
    let gate = Gate::default();
    let g = gate.clone();
    h.acl
        .async_rule("post.moderate", move |_, _: Post| g.wait());

    let scope = Scope::new();
    let post_signal = Signal::new(post(1));
    let m = scope.run(|| {
        provide_acl(&h.acl).unwrap();
        mount(
            |r| {
                render(
                    r,
                    view! {
                        <div>
                            <button can:delete.disable={post_signal.get()}>"Delete"</button>
                            <p can:read={post_signal.get()}>"Body"</p>
                            <p can:moderate={post_signal.get()}>"Queue"</p>
                        </div>
                    },
                )
            },
            RecordingRenderer::new(),
        )
    });
    let kids = |m: &penoos_ui_view::Mounted<RecordingRenderer>| {
        m.renderer.borrow().children(m.root).to_vec()
    };
    let (delete, body, queue) = {
        let k = kids(&m);
        (k[0], k[1], k[2])
    };

    // Signed out: everything is denied, and nothing is enabled before a decision.
    {
        let r = m.renderer.borrow();
        assert_eq!(r.attr(delete, "disabled"), Some(""));
        assert_eq!(r.attr(delete, "aria-disabled"), Some("true"));
        assert_eq!(r.attr(body, "hidden"), Some(""));
        assert_eq!(r.style(body, "display"), Some("none"));
    }

    // Sign in: the read check allows at once, delete stays denied, moderation is pending.
    h.acl.set_subject(Some(Subject::new("ada")));
    h.settle();
    {
        let r = m.renderer.borrow();
        assert_eq!(r.attr(body, "hidden"), None);
        assert_eq!(r.style(body, "display"), None);
        assert_eq!(r.attr(delete, "disabled"), Some(""));
        assert_eq!(r.attr(queue, "hidden"), Some(""));
        assert_eq!(
            r.attr(queue, "aria-busy"),
            Some("true"),
            "pending is announced"
        );
    }

    // The async answer enables it and clears the busy state.
    gate.open(Decision::Allow);
    h.settle();
    {
        let r = m.renderer.borrow();
        assert_eq!(r.attr(queue, "hidden"), None);
        assert_eq!(r.attr(queue, "aria-busy"), None);
    }

    // A role change updates the same elements without a remount.
    h.acl.set_subject(Some(Subject::new("ada").role("admin")));
    h.settle();
    {
        let r = m.renderer.borrow();
        assert_eq!(r.attr(delete, "disabled"), None);
        assert_eq!(r.attr(delete, "aria-disabled"), None);
    }
    assert_eq!(kids(&m), vec![delete, body, queue]);
    scope.dispose();
}

#[test]
fn without_a_provider_can_denies() {
    let m = mount(
        |r| render(r, view! { <p can:anything={NoResource}>"x"</p> }),
        RecordingRenderer::new(),
    );
    assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), Some(""));
}

#[test]
fn the_route_guard_redirects_denied_users_and_waits_for_pending_checks() {
    let h =
        Harness::new(Policy::new().rule("admin.read", |s| Decision::allow_if(s.has_role("admin"))));
    let gate = Gate::default();
    let g = gate.clone();
    h.acl.async_action_rule("slow.read", move |_| g.wait());

    let mut table = RouteTable::<()>::new();
    table.add(RouteSpec::new("/")).unwrap();
    table.add(RouteSpec::new("/403")).unwrap();
    table
        .add(RouteSpec::new("/admin").guard(access_guard(&h.acl, "admin.read", "/403")))
        .unwrap();
    table
        .add(RouteSpec::new("/slow").guard(access_guard(&h.acl, "slow.read", "/403")))
        .unwrap();
    let router = Router::new(table, MemoryHistory::new("/"));

    assert_eq!(router.navigate("/admin"), Outcome::Navigated);
    assert_eq!(router.current().location.path(), "/403");

    h.acl.set_subject(Some(Subject::new("a").role("admin")));
    assert_eq!(router.navigate("/admin"), Outcome::Navigated);
    assert_eq!(router.current().location.path(), "/admin");

    assert_eq!(
        router.navigate("/slow"),
        Outcome::Cancelled,
        "not entered while pending"
    );
    assert_eq!(router.current().location.path(), "/admin");
}
