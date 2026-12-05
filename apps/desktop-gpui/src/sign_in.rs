//! The one sign-in flow every surface drives.
//!
//! Settings, the editor's share export and the recording overlay used to each
//! run their own attempt. Two at once fought over the single deep-link slot and
//! the loser's teardown cleared the winner's, and each surface only learned
//! about sign-ins it had started itself. Here there is at most one attempt app
//! wide: starting while one is pending re-opens its browser page, every window
//! observes the same pending state, and every window hears the outcome.

use gpui::{App, AppContext, Context, Entity, EventEmitter, Global};

use crate::main_window::TargetType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignInOrigin {
    Settings,
    Editor,
    ScreenshotEditor,
    Overlay(TargetType),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInOutcome {
    SignedIn,
    Cancelled,
    TimedOut,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInEvent {
    Finished {
        origin: SignInOrigin,
        outcome: SignInOutcome,
    },
    AccountRefreshed,
}

pub struct SignIn {
    attempt: Option<SignInOrigin>,
}

struct SignInGlobal(Entity<SignIn>);

impl Global for SignInGlobal {}

impl EventEmitter<SignInEvent> for SignIn {}

impl SignIn {
    pub fn init(cx: &mut App) {
        let entity = cx.new(|_| Self { attempt: None });
        cx.set_global(SignInGlobal(entity));
    }

    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<SignInGlobal>().0.clone()
    }

    pub fn try_global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<SignInGlobal>().map(|global| global.0.clone())
    }

    pub fn is_pending(&self) -> bool {
        self.attempt.is_some()
    }

    pub fn pending_origin(&self) -> Option<SignInOrigin> {
        self.attempt
    }

    /// BeeRoll Screen Recorder has no accounts: nothing is opened and no attempt is
    /// ever pending. Kept so the (unreachable) callers still compile.
    pub fn start(&mut self, _origin: SignInOrigin, _cx: &mut Context<Self>) {}

    pub fn reopen(&mut self, _cx: &mut Context<Self>) {}

    pub fn cancel(&mut self, _cx: &mut Context<Self>) {}
}
