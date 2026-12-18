use utoipa::openapi::OpenApi;

const SPEC: &str = r##"{
  "openapi": "3.1.0",
  "info": {
    "title": "Laravel for Rust API",
    "version": "1.0.0",
    "description": "REST API for the Laravel for Rust template application."
  },
  "tags": [
    { "name": "System" },
    { "name": "Auth" },
    { "name": "MFA" },
    { "name": "Passkeys" },
    { "name": "Account" },
    { "name": "Manager Auth" },
    { "name": "Manager Account" },
    { "name": "Manager MFA" },
    { "name": "Manager Users" },
    { "name": "Manager Management" }
  ],
  "paths": {
    "/version": {
      "get": {
        "tags": ["System"],
        "summary": "Framework version",
        "security": [{}],
        "responses": {
          "200": { "description": "Returns the Laravel for Rust version" },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/health": {
      "get": {
        "tags": ["System"],
        "summary": "Health check",
        "security": [{}],
        "responses": {
          "200": { "description": "Service is healthy" },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/version": {
      "get": {
        "tags": ["System"],
        "summary": "Framework version",
        "security": [{}],
        "responses": {
          "200": { "description": "Returns the Laravel for Rust version" },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/health": {
      "get": {
        "tags": ["System"],
        "summary": "Health check",
        "security": [{}],
        "responses": {
          "200": { "description": "Service is healthy" },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/register": {
      "post": {
        "tags": ["Auth"],
        "summary": "Register a new user",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "name": { "type": "string", "maxLength": 255 },
                  "email": { "type": "string", "format": "email", "maxLength": 255 },
                  "password": { "type": "string", "format": "password" },
                  "device_name": { "type": "string" }
                },
                "required": ["name", "email", "password"]
              }
            }
          }
        },
        "responses": {
          "201": {
            "description": "User registered; token pair returned",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/TokenPair" } } }
          },
          "409": {
            "description": "Email already in use",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/login": {
      "post": {
        "tags": ["Auth"],
        "summary": "Authenticate a user",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "email": { "type": "string", "format": "email" },
                  "password": { "type": "string", "format": "password" },
                  "device_name": { "type": "string" }
                },
                "required": ["email", "password"]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "Token pair returned, or MFA challenge if required",
            "content": {
              "application/json": {
                "schema": {
                  "oneOf": [
                    { "$ref": "#/components/schemas/TokenPair" },
                    { "$ref": "#/components/schemas/MfaChallenge" }
                  ]
                }
              }
            }
          },
          "401": {
            "description": "Invalid credentials",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/refresh": {
      "post": {
        "tags": ["Auth"],
        "summary": "Refresh access and refresh tokens",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "access_token": { "type": "string" },
                  "refresh_token": { "type": "string" }
                },
                "required": ["refresh_token"]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "Fresh token pair",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/TokenPair" } } }
          },
          "401": {
            "description": "Invalid refresh token",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/logout": {
      "post": {
        "tags": ["Auth"],
        "summary": "Revoke the current session",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "204": { "description": "Session revoked" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/logout-all": {
      "post": {
        "tags": ["Auth"],
        "summary": "Revoke every session for the user",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "204": { "description": "All sessions revoked" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/password/forgot": {
      "post": {
        "tags": ["Auth"],
        "summary": "Request a password reset link",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "email": { "type": "string", "format": "email" } },
                "required": ["email"]
              }
            }
          }
        },
        "responses": {
          "202": { "description": "Reset link sent" },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/password/reset": {
      "post": {
        "tags": ["Auth"],
        "summary": "Reset password with a signed link token",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "token": { "type": "string" },
                  "email": { "type": "string", "format": "email" },
                  "password": { "type": "string", "format": "password" }
                },
                "required": ["token", "email", "password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Password reset" },
          "400": {
            "description": "Invalid or expired token",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/email/verify": {
      "post": {
        "tags": ["Auth"],
        "summary": "Verify email address",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "id": { "type": "integer" },
                  "hash": { "type": "string" },
                  "expires": { "type": "integer" },
                  "signature": { "type": "string" }
                },
                "required": ["id", "hash", "expires", "signature"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Email verified" },
          "400": {
            "description": "Invalid or expired verification link",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/email/resend": {
      "post": {
        "tags": ["Auth"],
        "summary": "Resend the email verification",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "202": { "description": "Verification email queued" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/mfa/email/send": {
      "post": {
        "tags": ["MFA"],
        "summary": "Send an email MFA code for an open challenge",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "challenge_token": { "type": "string" } },
                "required": ["challenge_token"]
              }
            }
          }
        },
        "responses": {
          "202": { "description": "Email code sent" },
          "400": {
            "description": "Challenge not found or expired",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/mfa/verify": {
      "post": {
        "tags": ["MFA"],
        "summary": "Verify an MFA challenge and complete login",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "challenge_token": { "type": "string" },
                  "method": { "type": "string", "enum": ["email", "totp", "passkey"] },
                  "code": { "type": "string" },
                  "device_name": { "type": "string" },
                  "remember_device": { "type": "boolean" }
                },
                "required": ["challenge_token", "method", "code"]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "MFA verified; token pair returned",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/TokenPair" } } }
          },
          "400": {
            "description": "Invalid code or expired challenge",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/mfa/passkey/options": {
      "post": {
        "tags": ["MFA"],
        "summary": "Get WebAuthn options for verifying an MFA passkey",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "challenge_token": { "type": "string" } },
                "required": ["challenge_token"]
              }
            }
          }
        },
        "responses": {
          "200": { "description": "Passkey login options" },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/mfa/passkey/verify": {
      "post": {
        "tags": ["MFA"],
        "summary": "Verify an MFA passkey assertion and complete login",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "challenge_token": { "type": "string" },
                  "credential": { "type": "string" },
                  "device_name": { "type": "string" },
                  "remember_device": { "type": "boolean" }
                },
                "required": ["challenge_token", "credential"]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "MFA passkey verified; token pair returned",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/TokenPair" } } }
          },
          "400": {
            "description": "Invalid passkey assertion",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/passkey/options": {
      "post": {
        "tags": ["Passkeys"],
        "summary": "Get passkey login options",
        "security": [{}],
        "responses": {
          "200": { "description": "Passkey login options" },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/auth/passkey/login": {
      "post": {
        "tags": ["Passkeys"],
        "summary": "Login with a passkey",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "options_token": { "type": "string" },
                  "credential": { "type": "string" },
                  "device_name": { "type": "string" }
                },
                "required": ["options_token", "credential"]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "Passkey login successful; token pair or MFA challenge returned",
            "content": {
              "application/json": {
                "schema": {
                  "oneOf": [
                    { "$ref": "#/components/schemas/TokenPair" },
                    { "$ref": "#/components/schemas/MfaChallenge" }
                  ]
                }
              }
            }
          },
          "400": {
            "description": "Invalid passkey assertion",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/profile": {
      "get": {
        "tags": ["Account"],
        "summary": "View the authenticated user's profile",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Profile resource" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "patch": {
        "tags": ["Account"],
        "summary": "Update the authenticated user's profile",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": false,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "name": { "type": "string", "maxLength": 255 },
                  "email": { "type": "string", "format": "email", "maxLength": 255 },
                  "current_password": { "type": "string", "format": "password" }
                }
              }
            }
          }
        },
        "responses": {
          "200": { "description": "Updated profile resource" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account": {
      "delete": {
        "tags": ["Account"],
        "summary": "Delete the authenticated user's account",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Account deleted" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/password": {
      "put": {
        "tags": ["Account"],
        "summary": "Change the authenticated user's password",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "current_password": { "type": "string", "format": "password" },
                  "password": { "type": "string", "format": "password" }
                },
                "required": ["current_password", "password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Password changed" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/sessions": {
      "get": {
        "tags": ["Account"],
        "summary": "List active sessions for the authenticated user",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Session list" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/sessions/{session}": {
      "delete": {
        "tags": ["Account"],
        "summary": "Revoke a single session",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "session", "in": "path", "required": true, "description": "Session ID" }],
        "responses": {
          "204": { "description": "Session revoked" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "Session not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/email/confirm": {
      "post": {
        "tags": ["Account"],
        "summary": "Confirm a pending email address change",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "id": { "type": "integer" },
                  "hash": { "type": "string" },
                  "expires": { "type": "integer" },
                  "signature": { "type": "string" }
                },
                "required": ["id", "hash", "expires", "signature"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Email address updated" },
          "400": {
            "description": "Invalid or expired confirmation link",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/email/pending": {
      "delete": {
        "tags": ["Account"],
        "summary": "Cancel a pending email address change",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "204": { "description": "Pending email change cancelled" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/mfa": {
      "get": {
        "tags": ["MFA"],
        "summary": "Get MFA status for the authenticated user",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "MFA status: enabled methods, recovery codes available, trusted device count" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/mfa/totp": {
      "post": {
        "tags": ["MFA"],
        "summary": "Start TOTP setup (returns secret + QR code URL)",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "200": { "description": "TOTP setup data (secret, provisioning URI, QR code)" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "delete": {
        "tags": ["MFA"],
        "summary": "Destroy TOTP",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "TOTP destroyed" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/mfa/totp/confirm": {
      "post": {
        "tags": ["MFA"],
        "summary": "Confirm TOTP setup with a valid code; recovery codes returned once",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "code": { "type": "string" } },
                "required": ["code"]
              }
            }
          }
        },
        "responses": {
          "200": { "description": "Recovery codes returned" },
          "400": {
            "description": "Invalid TOTP code",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/mfa/email": {
      "post": {
        "tags": ["MFA"],
        "summary": "Enable email OTP",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Email OTP enabled" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "delete": {
        "tags": ["MFA"],
        "summary": "Destroy email OTP",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Email OTP destroyed" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/mfa/recovery-codes": {
      "get": {
        "tags": ["MFA"],
        "summary": "Show recovery code status (count available)",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Recovery code status" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "post": {
        "tags": ["MFA"],
        "summary": "Regenerate recovery codes (old codes invalidated)",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "200": { "description": "New recovery codes" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/trusted-devices": {
      "get": {
        "tags": ["MFA"],
        "summary": "List trusted devices",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Trusted device list" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/trusted-devices/{trustedDevice}": {
      "delete": {
        "tags": ["MFA"],
        "summary": "Destroy a trusted device",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "trustedDevice", "in": "path", "required": true, "description": "Trusted device ID" }],
        "responses": {
          "204": { "description": "Trusted device destroyed" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "Trusted device not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/passkeys/options": {
      "post": {
        "tags": ["Passkeys"],
        "summary": "Get passkey registration options",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "200": { "description": "Passkey registration options" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/passkeys": {
      "get": {
        "tags": ["Passkeys"],
        "summary": "List registered passkeys",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Passkey list" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "post": {
        "tags": ["Passkeys"],
        "summary": "Register a passkey",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "credential": { "type": "string" },
                  "name": { "type": "string" }
                },
                "required": ["credential"]
              }
            }
          }
        },
        "responses": {
          "201": { "description": "Passkey registered" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/account/passkeys/{passkeyId}": {
      "delete": {
        "tags": ["Passkeys"],
        "summary": "Delete a passkey",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "passkeyId", "in": "path", "required": true, "description": "Passkey ID" }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Passkey deleted" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "Passkey not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/auth/login": {
      "post": {
        "tags": ["Manager Auth"],
        "summary": "Authenticate a manager",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "email": { "type": "string", "format": "email" },
                  "password": { "type": "string", "format": "password" },
                  "device_name": { "type": "string" }
                },
                "required": ["email", "password"]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "Manager token pair, or MFA challenge if required",
            "content": {
              "application/json": {
                "schema": {
                  "oneOf": [
                    { "$ref": "#/components/schemas/TokenPair" },
                    { "$ref": "#/components/schemas/MfaChallenge" }
                  ]
                }
              }
            }
          },
          "401": {
            "description": "Invalid credentials",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/auth/refresh": {
      "post": {
        "tags": ["Manager Auth"],
        "summary": "Refresh manager tokens",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "access_token": { "type": "string" },
                  "refresh_token": { "type": "string" }
                },
                "required": ["refresh_token"]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "Fresh manager token pair",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/TokenPair" } } }
          },
          "401": {
            "description": "Invalid refresh token",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/auth/logout": {
      "post": {
        "tags": ["Manager Auth"],
        "summary": "Revoke the current manager session",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "204": { "description": "Session revoked" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/auth/logout-all": {
      "post": {
        "tags": ["Manager Auth"],
        "summary": "Revoke every manager session",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "204": { "description": "All sessions revoked" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/auth/password/forgot": {
      "post": {
        "tags": ["Manager Auth"],
        "summary": "Request a manager password reset link",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "email": { "type": "string", "format": "email" } },
                "required": ["email"]
              }
            }
          }
        },
        "responses": {
          "202": { "description": "Reset link sent" },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/auth/password/reset": {
      "post": {
        "tags": ["Manager Auth"],
        "summary": "Reset a manager password",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "token": { "type": "string" },
                  "email": { "type": "string", "format": "email" },
                  "password": { "type": "string", "format": "password" }
                },
                "required": ["token", "email", "password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Password reset" },
          "400": {
            "description": "Invalid or expired token",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/auth/mfa/email/send": {
      "post": {
        "tags": ["Manager MFA"],
        "summary": "Send an email MFA code for a manager challenge",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "challenge_token": { "type": "string" } },
                "required": ["challenge_token"]
              }
            }
          }
        },
        "responses": {
          "202": { "description": "Email code sent" },
          "400": {
            "description": "Challenge not found or expired",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/auth/mfa/verify": {
      "post": {
        "tags": ["Manager MFA"],
        "summary": "Verify a manager MFA challenge and complete login",
        "security": [{}],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "challenge_token": { "type": "string" },
                  "method": { "type": "string", "enum": ["email", "totp", "passkey"] },
                  "code": { "type": "string" },
                  "device_name": { "type": "string" },
                  "remember_device": { "type": "boolean" }
                },
                "required": ["challenge_token", "method", "code"]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "MFA verified; manager token pair returned",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/TokenPair" } } }
          },
          "400": {
            "description": "Invalid code or expired challenge",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/profile": {
      "get": {
        "tags": ["Manager Account"],
        "summary": "View the authenticated manager's profile",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Manager profile resource" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "patch": {
        "tags": ["Manager Account"],
        "summary": "Update the authenticated manager's profile",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": false,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "name": { "type": "string", "maxLength": 255 } }
              }
            }
          }
        },
        "responses": {
          "200": { "description": "Updated manager profile resource" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/password": {
      "put": {
        "tags": ["Manager Account"],
        "summary": "Change the authenticated manager's password",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "current_password": { "type": "string", "format": "password" },
                  "password": { "type": "string", "format": "password" }
                },
                "required": ["current_password", "password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Password changed" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/sessions": {
      "get": {
        "tags": ["Manager Account"],
        "summary": "List active manager sessions",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Session list" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/sessions/{session}": {
      "delete": {
        "tags": ["Manager Account"],
        "summary": "Revoke a manager session",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "session", "in": "path", "required": true, "description": "Session ID" }],
        "responses": {
          "204": { "description": "Session revoked" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "Session not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/mfa": {
      "get": {
        "tags": ["Manager MFA"],
        "summary": "Get MFA status for the authenticated manager",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "MFA status" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/mfa/totp": {
      "post": {
        "tags": ["Manager MFA"],
        "summary": "Start TOTP setup for a manager",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "200": { "description": "TOTP setup data" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "delete": {
        "tags": ["Manager MFA"],
        "summary": "Destroy TOTP for a manager",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "TOTP destroyed" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/mfa/totp/confirm": {
      "post": {
        "tags": ["Manager MFA"],
        "summary": "Confirm manager TOTP setup",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "code": { "type": "string" } },
                "required": ["code"]
              }
            }
          }
        },
        "responses": {
          "200": { "description": "Recovery codes returned" },
          "400": {
            "description": "Invalid TOTP code",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/mfa/email": {
      "post": {
        "tags": ["Manager MFA"],
        "summary": "Enable email OTP for a manager",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Email OTP enabled" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "delete": {
        "tags": ["Manager MFA"],
        "summary": "Destroy email OTP for a manager",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "204": { "description": "Email OTP destroyed" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/mfa/recovery-codes": {
      "get": {
        "tags": ["Manager MFA"],
        "summary": "Show manager recovery code status",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Recovery code status" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "post": {
        "tags": ["Manager MFA"],
        "summary": "Regenerate manager recovery codes",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": { "password": { "type": "string", "format": "password" } },
                "required": ["password"]
              }
            }
          }
        },
        "responses": {
          "200": { "description": "New recovery codes" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/trusted-devices": {
      "get": {
        "tags": ["Manager MFA"],
        "summary": "List manager trusted devices",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Trusted device list" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/account/trusted-devices/{trustedDevice}": {
      "delete": {
        "tags": ["Manager MFA"],
        "summary": "Destroy a manager trusted device",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "trustedDevice", "in": "path", "required": true, "description": "Trusted device ID" }],
        "responses": {
          "204": { "description": "Trusted device destroyed" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "Trusted device not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/users": {
      "get": {
        "tags": ["Manager Users"],
        "summary": "List users (any manager role)",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Paginated user list" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden (requires a manager role)",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "post": {
        "tags": ["Manager Users"],
        "summary": "Create a user (any manager role)",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "name": { "type": "string" },
                  "email": { "type": "string", "format": "email" },
                  "password": { "type": "string" },
                  "status": { "type": "string", "enum": ["active", "suspended"] }
                },
                "required": ["name", "email", "password"]
              }
            }
          }
        },
        "responses": {
          "201": { "description": "User created" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/users/{user}": {
      "get": {
        "tags": ["Manager Users"],
        "summary": "Get a single user",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "user", "in": "path", "required": true, "description": "User ID" }],
        "responses": {
          "200": { "description": "User resource" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "User not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "put": {
        "tags": ["Manager Users"],
        "summary": "Update a user",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "user", "in": "path", "required": true, "description": "User ID" }],
        "requestBody": {
          "required": false,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "name": { "type": "string" },
                  "email": { "type": "string", "format": "email" },
                  "password": { "type": "string" },
                  "status": { "type": "string", "enum": ["active", "suspended"] }
                }
              }
            }
          }
        },
        "responses": {
          "200": { "description": "Updated user resource" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "User not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "delete": {
        "tags": ["Manager Users"],
        "summary": "Delete a user",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "user", "in": "path", "required": true, "description": "User ID" }],
        "responses": {
          "204": { "description": "User deleted" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "User not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/managers": {
      "get": {
        "tags": ["Manager Management"],
        "summary": "List managers (super manager only)",
        "security": [{ "BearerAuth": [] }],
        "responses": {
          "200": { "description": "Manager list" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden (super manager role required)",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "post": {
        "tags": ["Manager Management"],
        "summary": "Create a manager (super manager only)",
        "security": [{ "BearerAuth": [] }],
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "name": { "type": "string" },
                  "email": { "type": "string", "format": "email" },
                  "password": { "type": "string" },
                  "status": { "type": "string", "enum": ["active", "suspended"] },
                  "roles": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["name", "email", "password"]
              }
            }
          }
        },
        "responses": {
          "201": { "description": "Manager created" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    },
    "/api/manager/managers/{manager}": {
      "get": {
        "tags": ["Manager Management"],
        "summary": "Get a single manager (super manager only)",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "manager", "in": "path", "required": true, "description": "Manager ID" }],
        "responses": {
          "200": { "description": "Manager resource" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "Manager not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "put": {
        "tags": ["Manager Management"],
        "summary": "Update a manager (super manager only)",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "manager", "in": "path", "required": true, "description": "Manager ID" }],
        "requestBody": {
          "required": false,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "properties": {
                  "name": { "type": "string" },
                  "email": { "type": "string", "format": "email" },
                  "password": { "type": "string" },
                  "status": { "type": "string", "enum": ["active", "suspended"] },
                  "roles": { "type": "array", "items": { "type": "string" } }
                }
              }
            }
          }
        },
        "responses": {
          "200": { "description": "Updated manager resource" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "Manager not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "422": {
            "description": "Validation failed",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      },
      "delete": {
        "tags": ["Manager Management"],
        "summary": "Delete a manager (super manager only)",
        "security": [{ "BearerAuth": [] }],
        "parameters": [{ "name": "manager", "in": "path", "required": true, "description": "Manager ID" }],
        "responses": {
          "204": { "description": "Manager deleted" },
          "401": {
            "description": "Unauthenticated",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "403": {
            "description": "Forbidden",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "404": {
            "description": "Manager not found",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          },
          "500": {
            "description": "Internal server error",
            "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } } }
          }
        }
      }
    }
  },
  "components": {
    "securitySchemes": {
      "BearerAuth": { "type": "http", "scheme": "bearer", "bearerFormat": "JWT" }
    },
    "schemas": {
      "ErrorEnvelope": {
        "type": "object",
        "properties": {
          "message": { "type": "string" },
          "code": { "type": "string" },
          "errors": { "type": "object" },
          "request_id": { "type": "string" }
        }
      },
      "TokenPair": {
        "type": "object",
        "properties": {
          "access_token": { "type": "string" },
          "refresh_token": { "type": "string" },
          "token_type": { "type": "string" },
          "expires_in": { "type": "integer" }
        }
      },
      "MfaChallenge": {
        "type": "object",
        "properties": {
          "challenge_token": { "type": "string" },
          "method": { "type": "string" }
        }
      }
    }
  }
}
"##;

pub async fn serve_openapi() -> axum::Json<OpenApi> {
    axum::Json(serde_json::from_str(SPEC).expect("OpenAPI spec must be valid"))
}

pub async fn serve_scalar_ui() -> axum::response::Html<&'static str> {
    axum::response::Html(
        r#"<!doctype html>
<html>
  <head>
    <title>API Documentation</title>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
  </head>
  <body>
    <script
      id="api-reference"
      data-url="/api/docs/openapi.json">
    </script>
    <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
  </body>
</html>"#,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_deserializes_into_openapi() {
        let openapi: OpenApi = serde_json::from_str(SPEC).unwrap();
        assert!(!openapi.paths.paths.is_empty());
        assert!(openapi.paths.paths.contains_key("/api/auth/login"));
        assert!(openapi.paths.paths.contains_key("/api/manager/users"));
    }
}
