use super::Locale;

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

    super::texts::apply_replacements(template, replace)
}
