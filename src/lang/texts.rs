use super::Locale;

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

pub(crate) fn apply_replacements(template: &str, replace: &[(&str, String)]) -> String {
    let mut out = template.to_owned();
    for (key, val) in replace {
        let needle = format!(":{key}");
        out = out.replace(&needle, val);
    }
    out
}
