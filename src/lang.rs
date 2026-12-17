use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    En,
    Ja,
}

impl Locale {
    pub const SUPPORTED: [&'static str; 2] = ["en", "ja"];

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ja => "ja",
        }
    }

    pub fn parse(tag: &str) -> Option<Self> {
        let primary = tag.trim().split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();

        match primary.as_str() {
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            _ => None,
        }
    }

    pub fn from_accept_language(header: Option<&str>, fallback: Self) -> Self {
        let Some(header) = header.map(str::trim).filter(|s| !s.is_empty()) else {
            return fallback;
        };

        let mut candidates: Vec<(f32, usize, Self)> = Vec::new();
        for (idx, part) in header.split(',').enumerate() {
            let mut segments = part.split(';');
            let lang_tag = segments.next().unwrap_or("").trim();
            if lang_tag.is_empty() || lang_tag == "*" {
                continue;
            }
            let Some(locale) = Self::parse(lang_tag) else {
                continue;
            };
            let mut q = 1.0_f32;
            for param in segments {
                let param = param.trim();
                if let Some(raw_q) = param.strip_prefix("q=")
                    && let Ok(parsed) = raw_q.trim().parse::<f32>()
                {
                    q = parsed.clamp(0.0, 1.0);
                }
            }
            if q > 0.0 {
                candidates.push((q, idx, locale));
            }
        }

        candidates.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.1.cmp(&b.1))
        });

        candidates.first().map(|c| c.2).unwrap_or(fallback)
    }
}

pub fn error_message(locale: Locale, code: &str, replace: &[(&str, String)]) -> String {
    let template = match (locale, code) {
        (Locale::En, "validation.failed") => "The given data was invalid.",
        (Locale::En, "auth.unauthenticated") => "Unauthenticated.",
        (Locale::En, "auth.forbidden") => "This action is unauthorized.",
        (Locale::En, "auth.invalid_credentials") => "These credentials do not match our records.",
        (Locale::En, "auth.account_disabled") => "This account has been disabled.",
        (Locale::En, "auth.invalid_refresh_token") => {
            "The refresh token is invalid or has already been used. Please sign in again."
        }
        (Locale::En, "auth.email_not_verified") => "Your email address is not verified.",
        (Locale::En, "auth.email_already_verified") => "Your email address is already verified.",
        (Locale::En, "auth.invalid_verification_link") => "The verification link is invalid.",
        (Locale::En, "auth.verification_link_expired") => {
            "The verification link has expired. Please request a new one."
        }
        (Locale::En, "auth.invalid_reset_token") => "This password reset link is invalid or has expired.",
        (Locale::En, "resource.not_found") => "The requested resource was not found.",
        (Locale::En, "request.method_not_allowed") => "The request method is not supported for this resource.",
        (Locale::En, "request.too_many") => "Too many requests. Please try again in :seconds seconds.",
        (Locale::En, "request.error") => "The request could not be processed.",
        (Locale::En, "server.error") => "Something went wrong. Please try again later.",
        (Locale::En, "mfa.challenge_expired") => "The verification session has expired. Please sign in again.",
        (Locale::En, "mfa.invalid_code") => "The verification code is invalid.",
        (Locale::En, "mfa.too_many_attempts") => "Too many failed verification attempts. Please sign in again.",
        (Locale::En, "mfa.method_not_available") => "This verification method is not enabled for the account.",
        (Locale::En, "mfa.totp_already_enabled") => "Authenticator app verification is already enabled.",
        (Locale::En, "mfa.totp_not_pending") => "Start the authenticator app setup before confirming it.",
        (Locale::En, "mfa.totp_not_enabled") => "Authenticator app verification is not enabled.",
        (Locale::En, "mfa.email_otp_already_enabled") => "Email verification codes are already enabled.",
        (Locale::En, "mfa.email_otp_not_enabled") => "Email verification codes are not enabled.",
        (Locale::En, "mfa.email_otp_not_allowed_with_strong_factor") => {
            "Email verification codes cannot be enabled while an authenticator app or passkey is set up."
        }
        (Locale::En, "mfa.passkey_options_expired") => "The passkey request has expired. Please try again.",
        (Locale::En, "mfa.invalid_passkey") => "The passkey could not be verified.",
        (Locale::En, "account.email_change_link_invalid") => "The email confirmation link is invalid.",
        (Locale::En, "account.email_change_link_expired") => {
            "The email confirmation link has expired. Please request the change again."
        }
        (Locale::En, "account.email_taken") => "This email address is already used by another account.",
        (Locale::En, "account.no_pending_email_change") => "There is no pending email change.",
        (Locale::En, "manager.last_active_super_manager") => {
            "The last active super manager cannot be suspended, deleted or lose the super manager role."
        }

        (Locale::Ja, "validation.failed") => "入力内容に誤りがあります。",
        (Locale::Ja, "auth.unauthenticated") => "認証されていません。",
        (Locale::Ja, "auth.forbidden") => "この操作を行う権限がありません。",
        (Locale::Ja, "auth.invalid_credentials") => "メールアドレスまたはパスワードが正しくありません。",
        (Locale::Ja, "auth.account_disabled") => "このアカウントは無効化されています。",
        (Locale::Ja, "auth.invalid_refresh_token") => {
            "リフレッシュトークンが無効、または既に使用されています。再度ログインしてください。"
        }
        (Locale::Ja, "auth.email_not_verified") => "メールアドレスが確認されていません。",
        (Locale::Ja, "auth.email_already_verified") => "メールアドレスは既に確認済みです。",
        (Locale::Ja, "auth.invalid_verification_link") => "確認リンクが無効です。",
        (Locale::Ja, "auth.verification_link_expired") => {
            "確認リンクの有効期限が切れました。再度リクエストしてください。"
        }
        (Locale::Ja, "auth.invalid_reset_token") => "パスワードリセットのリンクが無効、または有効期限が切れています。",
        (Locale::Ja, "resource.not_found") => "指定されたリソースが見つかりません。",
        (Locale::Ja, "request.method_not_allowed") => "このリソースではサポートされていないリクエストメソッドです。",
        (Locale::Ja, "request.too_many") => "リクエストが多すぎます。:seconds 秒後に再度お試しください。",
        (Locale::Ja, "request.error") => "リクエストを処理できませんでした。",
        (Locale::Ja, "server.error") => "エラーが発生しました。しばらくしてから再度お試しください。",
        (Locale::Ja, "mfa.challenge_expired") => "認証セッションの有効期限が切れました。再度ログインしてください。",
        (Locale::Ja, "mfa.invalid_code") => "認証コードが正しくありません。",
        (Locale::Ja, "mfa.too_many_attempts") => "認証の失敗回数が上限に達しました。再度ログインしてください。",
        (Locale::Ja, "mfa.method_not_available") => "この認証方法はアカウントで有効になっていません。",
        (Locale::Ja, "mfa.totp_already_enabled") => "認証アプリによる認証はすでに有効です。",
        (Locale::Ja, "mfa.totp_not_pending") => "確認の前に認証アプリの設定を開始してください。",
        (Locale::Ja, "mfa.totp_not_enabled") => "認証アプリによる認証は有効になっていません。",
        (Locale::Ja, "mfa.email_otp_already_enabled") => "メールによる認証コードはすでに有効です。",
        (Locale::Ja, "mfa.email_otp_not_enabled") => "メールによる認証コードは有効になっていません。",
        (Locale::Ja, "mfa.email_otp_not_allowed_with_strong_factor") => {
            "認証アプリまたはパスキーが設定されている間は、メールによる認証コードを有効にできません。"
        }
        (Locale::Ja, "mfa.passkey_options_expired") => {
            "パスキーのリクエストの有効期限が切れました。もう一度お試しください。"
        }
        (Locale::Ja, "mfa.invalid_passkey") => "パスキーを検証できませんでした。",
        (Locale::Ja, "account.email_change_link_invalid") => "メールアドレス確認リンクが無効です。",
        (Locale::Ja, "account.email_change_link_expired") => {
            "メールアドレス確認リンクの有効期限が切れました。もう一度変更をリクエストしてください。"
        }
        (Locale::Ja, "account.email_taken") => "このメールアドレスは他のアカウントで使用されています。",
        (Locale::Ja, "account.no_pending_email_change") => "保留中のメールアドレス変更はありません。",
        (Locale::Ja, "manager.last_active_super_manager") => {
            "最後の有効なスーパーマネージャーを停止・削除したり、スーパーマネージャーロールを外したりすることはできません。"
        }

        (_, other) => return other.to_owned(),
    };

    apply_replacements(template, replace)
}

pub fn text(locale: Locale, key: &str, replace: &[(&str, String)]) -> String {
    let template = match (locale, key) {
        (Locale::En, "auth_notifications.verify_email.subject") => "Verify your email address",
        (Locale::En, "auth_notifications.verify_email.intro") => {
            "Please click the button below to verify your email address."
        }
        (Locale::En, "auth_notifications.verify_email.action") => "Verify email address",
        (Locale::En, "auth_notifications.verify_email.expire") => "This link will expire in :minutes minutes.",
        (Locale::En, "auth_notifications.verify_email.outro") => {
            "If you did not create an account, no further action is required."
        }
        (Locale::En, "auth_notifications.verify_new_email.subject") => "Confirm your new email address",
        (Locale::En, "auth_notifications.verify_new_email.intro") => {
            "A request was made to use this address for your account. Click the button below to confirm it."
        }
        (Locale::En, "auth_notifications.verify_new_email.action") => "Confirm email address",
        (Locale::En, "auth_notifications.verify_new_email.expire") => "This link will expire in :minutes minutes.",
        (Locale::En, "auth_notifications.verify_new_email.outro") => {
            "If you did not request this change, no further action is required: your account keeps its current address."
        }
        (Locale::En, "auth_notifications.email_change_requested.subject") => "Email change requested",
        (Locale::En, "auth_notifications.email_change_requested.intro") => {
            "A request was made to change the email address of your account. The change only takes effect once the new address is confirmed."
        }
        (Locale::En, "auth_notifications.email_change_requested.not_you") => {
            "If this was not you, change your password right away and contact support."
        }
        (Locale::En, "auth_notifications.reset_password.subject") => "Reset your password",
        (Locale::En, "auth_notifications.reset_password.intro") => {
            "You are receiving this email because we received a password reset request for your account."
        }
        (Locale::En, "auth_notifications.reset_password.action") => "Reset password",
        (Locale::En, "auth_notifications.reset_password.expire") => {
            "This password reset link will expire in :minutes minutes."
        }
        (Locale::En, "auth_notifications.reset_password.outro") => {
            "If you did not request a password reset, no further action is required."
        }
        (Locale::En, "mfa.methods.totp") => "Authenticator app",
        (Locale::En, "mfa.methods.email") => "Email code",
        (Locale::En, "mfa.methods.recovery_code") => "Recovery code",
        (Locale::En, "mfa.methods.passkey") => "Passkey",
        (Locale::En, "mfa.email_otp.subject") => "Your sign-in verification code",
        (Locale::En, "mfa.email_otp.intro") => "Use the following code to finish signing in:",
        (Locale::En, "mfa.email_otp.expires") => "The code expires in :minutes minutes.",
        (Locale::En, "mfa.email_otp.ignore") => "If you did not try to sign in, change your password.",
        (Locale::En, "mfa.alerts.method_enabled.subject") => "Two-step verification method added",
        (Locale::En, "mfa.alerts.method_enabled.body") => {
            ":method was enabled for two-step verification on your account."
        }
        (Locale::En, "mfa.alerts.method_disabled.subject") => "Two-step verification method removed",
        (Locale::En, "mfa.alerts.method_disabled.body") => {
            ":method was disabled for two-step verification on your account."
        }
        (Locale::En, "mfa.alerts.recovery_code_used.subject") => "A recovery code was used",
        (Locale::En, "mfa.alerts.recovery_code_used.body") => "A recovery code was used to sign in to your account.",
        (Locale::En, "mfa.alerts.not_you") => {
            "If this was not you, change your password and review your security settings immediately."
        }

        (Locale::Ja, "auth_notifications.verify_email.subject") => "メールアドレスの確認",
        (Locale::Ja, "auth_notifications.verify_email.intro") => {
            "下のボタンをクリックして、メールアドレスを確認してください。"
        }
        (Locale::Ja, "auth_notifications.verify_email.action") => "メールアドレスを確認する",
        (Locale::Ja, "auth_notifications.verify_email.expire") => "このリンクの有効期限は :minutes 分です。",
        (Locale::Ja, "auth_notifications.verify_email.outro") => {
            "アカウントを作成していない場合は、このメールを無視してください。"
        }
        (Locale::Ja, "auth_notifications.verify_new_email.subject") => "新しいメールアドレスの確認",
        (Locale::Ja, "auth_notifications.verify_new_email.intro") => {
            "このメールアドレスをアカウントで使用するリクエストを受け付けました。下のボタンをクリックして確認してください。"
        }
        (Locale::Ja, "auth_notifications.verify_new_email.action") => "メールアドレスを確認する",
        (Locale::Ja, "auth_notifications.verify_new_email.expire") => "このリンクの有効期限は :minutes 分です。",
        (Locale::Ja, "auth_notifications.verify_new_email.outro") => {
            "この変更をリクエストしていない場合は、このメールを無視してください。アカウントのメールアドレスは変更されません。"
        }
        (Locale::Ja, "auth_notifications.email_change_requested.subject") => "メールアドレス変更のリクエスト",
        (Locale::Ja, "auth_notifications.email_change_requested.intro") => {
            "アカウントのメールアドレス変更がリクエストされました。新しいメールアドレスが確認されるまで変更は反映されません。"
        }
        (Locale::Ja, "auth_notifications.email_change_requested.not_you") => {
            "お心当たりがない場合は、すぐにパスワードを変更し、サポートまでご連絡ください。"
        }
        (Locale::Ja, "auth_notifications.reset_password.subject") => "パスワードの再設定",
        (Locale::Ja, "auth_notifications.reset_password.intro") => {
            "パスワード再設定のリクエストを受け付けたため、このメールをお送りしています。"
        }
        (Locale::Ja, "auth_notifications.reset_password.action") => "パスワードを再設定する",
        (Locale::Ja, "auth_notifications.reset_password.expire") => "このリンクの有効期限は :minutes 分です。",
        (Locale::Ja, "auth_notifications.reset_password.outro") => {
            "パスワードの再設定をリクエストしていない場合は、このメールを無視してください。"
        }
        (Locale::Ja, "mfa.methods.totp") => "認証アプリ",
        (Locale::Ja, "mfa.methods.email") => "メール認証コード",
        (Locale::Ja, "mfa.methods.recovery_code") => "リカバリーコード",
        (Locale::Ja, "mfa.methods.passkey") => "パスキー",
        (Locale::Ja, "mfa.email_otp.subject") => "ログイン認証コード",
        (Locale::Ja, "mfa.email_otp.intro") => "次のコードを入力してログインを完了してください。",
        (Locale::Ja, "mfa.email_otp.expires") => "このコードの有効期限は :minutes 分です。",
        (Locale::Ja, "mfa.email_otp.ignore") => "ログインした覚えがない場合は、パスワードを変更してください。",
        (Locale::Ja, "mfa.alerts.method_enabled.subject") => "2段階認証の方法が追加されました",
        (Locale::Ja, "mfa.alerts.method_enabled.body") => "アカウントの2段階認証で「:method」が有効になりました。",
        (Locale::Ja, "mfa.alerts.method_disabled.subject") => "2段階認証の方法が削除されました",
        (Locale::Ja, "mfa.alerts.method_disabled.body") => "アカウントの2段階認証で「:method」が無効になりました。",
        (Locale::Ja, "mfa.alerts.recovery_code_used.subject") => "リカバリーコードが使用されました",
        (Locale::Ja, "mfa.alerts.recovery_code_used.body") => {
            "リカバリーコードを使用してアカウントにログインがありました。"
        }
        (Locale::Ja, "mfa.alerts.not_you") => {
            "お心当たりがない場合は、すぐにパスワードを変更し、セキュリティ設定を確認してください。"
        }

        (_, other) => return other.to_owned(),
    };

    apply_replacements(template, replace)
}

fn apply_replacements(template: &str, replace: &[(&str, String)]) -> String {
    let mut out = template.to_owned();
    for (key, val) in replace {
        let needle = format!(":{key}");
        out = out.replace(&needle, val);
    }
    out
}
