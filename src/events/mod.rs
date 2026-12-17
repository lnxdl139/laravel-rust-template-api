use laravel::event::Event;
use laravel::queue::Queueable;

use crate::enums::{AuthGuard, MfaMethod};
use crate::lang::Locale;

#[derive(Debug, Clone, Event, Queueable)]
pub struct UserRegistered {
    pub user_id: u64,
    pub email: String,
    pub name: String,
    pub locale: Locale,
}

#[derive(Debug, Clone, Event, Queueable)]
pub struct UserVerified {
    pub user_id: u64,
}

#[derive(Debug, Clone, Event, Queueable)]
pub struct PasswordResetCompleted {
    pub guard: AuthGuard,
    pub account_id: u64,
}

#[derive(Debug, Clone, Event, Queueable)]
pub struct UserEmailChangedEvent {
    pub user_id: u64,
    pub previous_email: String,
    pub current_email: String,
}

#[derive(Debug, Clone, Event, Queueable)]
pub struct UserPasswordChangedEvent {
    pub guard: AuthGuard,
    pub account_id: u64,
}

#[derive(Debug, Clone, Event, Queueable)]
pub struct UserLoggedOutEverywhereEvent {
    pub guard: AuthGuard,
    pub account_id: u64,
}

#[derive(Debug, Clone, Event, Queueable)]
pub struct MfaEnabledEvent {
    pub guard: AuthGuard,
    pub account_id: u64,
    pub email: String,
    pub name: String,
    pub method: MfaMethod,
    pub locale: Locale,
}

#[derive(Debug, Clone, Event, Queueable)]
pub struct MfaDisabledEvent {
    pub guard: AuthGuard,
    pub account_id: u64,
    pub email: String,
    pub name: String,
    pub method: MfaMethod,
    pub locale: Locale,
}

#[derive(Debug, Clone, Event, Queueable)]
pub struct RecoveryCodeUsedEvent {
    pub guard: AuthGuard,
    pub account_id: u64,
    pub email: String,
    pub name: String,
    pub remaining: usize,
    pub locale: Locale,
}
