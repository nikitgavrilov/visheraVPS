// src-backend/src/main.rs
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use vishera_backend::{
    auto_configure_dns, create_vishera_manager, debug_manager_state, generate_custom_rule_config,
    generate_optimized_dns_config, get_auth_manager, get_database_manager, get_dns_scan_results,
    get_status, get_vishera_manager, init_vishera_backend, is_backend_initialized, ping_server,
    quick_connect, quick_disconnect, test_dns_servers, RoutingMode, SessionManager, VisheraConfig,
    VisheraError, AUTH_MANAGER, DATABASE_MANAGER, TUN_INTERFACE, VISHERA_MANAGER,
};
// Исправляем импорты для структур базы данных
use vishera_backend::core::{CreateUserRequest, UpdateUserRequest};

#[derive(Parser)]
#[command(name = "Vishera Client")]
#[command(about = "CLI Vishera client with database support", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Connect to Vishera server
    Connect {
        /// VLESS URI (e.g., vless://uuid@server:443?security=reality...)
        #[arg(long)]
        uri: String,

        /// Routing mode
        #[arg(short, long, default_value = "global")]
        mode: RoutingMode,

        /// Custom rule set path (for custom mode)
        #[arg(long)]
        custom_rules: Option<PathBuf>,
    },

    /// Disconnect Vishera
    Disconnect,

    /// Get Vishera status
    Status,

    /// Check configuration
    Check {
        /// VLESS URI to check
        #[arg(long)]
        uri: String,
    },

    /// Test sing-box installation
    Test,

    /// Generate custom rule configuration
    GenerateCustomRules {
        /// Process names to include in rules
        #[arg(required = true)]
        processes: Vec<String>,
    },

    /// Test DNS servers (legacy method)
    TestDns,

    /// Auto-configure DNS servers (new improved method)
    AutoConfigureDns,

    /// Get DNS scan results
    DnsScanResults,

    /// Generate optimized DNS configuration
    GenerateDnsConfig,

    /// Ping a server
    Ping {
        /// Server hostname or IP
        #[arg(long)]
        server: String,

        /// Server port
        #[arg(short, long, default_value = "443")]
        port: u16,
    },

    /// Database operations
    Db {
        #[command(subcommand)]
        command: DbCommands,
    },

    /// User authentication and session management
    Auth {
        #[command(subcommand)]
        command: AuthCommands,
    },

    /// Diagnostic information
    Diagnostics,
}

#[derive(Subcommand)]
enum DbCommands {
    /// Create a test user
    CreateTestUser,

    /// Create user with custom data
    CreateUser {
        /// User ID
        #[arg(long)]
        user_id: String,

        /// Subscription days
        #[arg(short, long, default_value = "30")]
        days: u32,

        /// User key
        #[arg(short, long)]
        key: String,
    },

    /// List all users
    ListUsers,

    /// Get user by ID
    GetUser {
        /// User ID
        #[arg(long)]
        user_id: String,
    },

    /// Check user subscription
    CheckSubscription {
        /// User ID
        #[arg(long)]
        user_id: String,
    },

    /// Test database connection
    TestConnection,

    /// Update user servers
    UpdateUserServers {
        /// User ID
        #[arg(long)]
        user_id: String,

        /// USA server
        #[arg(long)]
        usa: Option<String>,

        /// Netherlands server
        #[arg(long)]
        netherlands: Option<String>,

        /// Germany server
        #[arg(long)]
        germany: Option<String>,

        /// Finland server
        #[arg(long)]
        finland: Option<String>,

        /// Serbia server
        #[arg(long)]
        serbia: Option<String>,

        /// Korea server
        #[arg(long)]
        korea: Option<String>,

        /// Kazakhstan server
        #[arg(long)]
        kazakhstan: Option<String>,

        /// Hong Kong server
        #[arg(long)]
        hongkong: Option<String>,
    },

    /// Delete user
    DeleteUser {
        /// User ID
        #[arg(long)]
        user_id: String,
    },

    /// Get user servers
    GetUserServers {
        /// User ID
        #[arg(long)]
        user_id: String,
    },
}

#[derive(Subcommand)]
enum AuthCommands {
    /// Authenticate with user key
    Login {
        /// User key for authentication
        #[arg(long)]
        user_key: String,
    },

    /// Get current session info
    Session,

    /// Validate current session
    Validate,

    /// Logout current user
    Logout,

    /// Get available locations for current user
    Locations,

    /// Refresh user data from database
    Refresh,

    /// Connect to specific location
    Connect {
        /// Location name (usa, netherlands, germany, etc.)
        #[arg(long)]
        location: String,

        /// Routing mode
        #[arg(short, long, default_value = "global")]
        mode: RoutingMode,
    },

    /// Get subscription information
    Subscription,
}

#[tokio::main]
async fn main() -> Result<(), VisheraError> {
    env_logger::init();

    // Инициализируем бэкенд с обработкой ошибок
    log::info!("🔧 Initializing Vishera backend...");
    match init_vishera_backend().await {
        Ok(()) => log::info!("✅ Backend initialized successfully"),
        Err(e) => {
            log::warn!("⚠️ Backend initialization warning: {}, continuing...", e);
            // Не прерываем выполнение, так как некоторые компоненты могут работать
        }
    }

    let cli = Cli::parse();

    // Для команд, требующих полной инициализации, проверяем статус
    match &cli.command {
        Commands::Auth { command: _ } | Commands::Db { command: _ } => {
            // Для auth и db команд проверяем инициализацию
            if !is_backend_initialized() {
                eprintln!("❌ Backend not properly initialized. Please check database connection and try again.");
                return Ok(());
            }
        }
        _ => {}
    }

    match cli.command {
        Commands::Connect {
            uri,
            mode,
            custom_rules,
        } => {
            println!("🔌 Connecting to Vishera...");
            println!("📡 URI: {}", uri);
            println!("🌐 Mode: {:?}", mode);
            println!("🔧 Interface: {}", TUN_INTERFACE);

            // Используем custom_rules чтобы избежать предупреждения
            let _ = &custom_rules;

            let status = quick_connect(&uri, mode).await?;
            println!("✅ Vishera connected successfully!");
            println!("   PID: {}", status.pid.unwrap_or(0));
            println!("   Running: {}", status.running);
            println!("   Connected: {}", status.connected);
            println!(
                "   Interface: {}",
                status.interface.unwrap_or("none".to_string())
            );
            println!("   Mode: {}", mode);

            if let Some(pid) = status.pid {
                std::fs::write("vishera.pid", pid.to_string())?;
                println!("   📝 PID saved to vishera.pid");
            }

            println!("🌍 Check your IP: curl ifconfig.me");
            println!("📊 Check connection: cargo run -- status");
        }

        Commands::Disconnect => {
            println!("🔴 Disconnecting Vishera...");

            let status = quick_disconnect().await?;
            println!("✅ Vishera disconnected");
            println!("   Running: {}", status.running);
            println!("   Connected: {}", status.connected);

            if std::path::Path::new("vishera.pid").exists() {
                std::fs::remove_file("vishera.pid")?;
                println!("   🗑️ PID file removed");
            }
        }

        Commands::Status => {
            println!("📊 Checking Vishera status...");

            let status = get_status().await;

            println!("📈 Vishera Status:");
            println!("   Running: {}", status.running);
            println!("   Connected: {}", status.connected);
            println!("   PID: {}", status.pid.unwrap_or(0));
            println!(
                "   Interface: {}",
                status.interface.unwrap_or("none".to_string())
            );

            if status.running {
                println!("   ✅ Vishera is active");
                println!("   🌍 Check your IP: curl ifconfig.me");
            } else {
                println!("   ❌ Vishera is not running");
            }

            if std::path::Path::new("vishera.pid").exists() {
                if let Ok(pid_content) = std::fs::read_to_string("vishera.pid") {
                    println!("   📁 PID file exists: {}", pid_content.trim());
                }
            }
        }

        Commands::Check { uri } => {
            println!("🔍 Checking configuration...");
            println!("📡 URI: {}", uri);
            println!("🔧 Interface: {}", TUN_INTERFACE);

            match VisheraConfig::from_vless_uri(&uri).await {
                Ok(config) => {
                    println!("✅ URI parsed successfully");
                    println!("📋 Configuration:");
                    println!("   Server: {}", config.proxy["server"]);
                    println!("   Port: {}", config.proxy["server_port"]);
                    println!("   UUID: {}", config.proxy["uuid"]);
                    println!(
                        "   Flow: {}",
                        config.proxy.get("flow").unwrap_or(&serde_json::Value::Null)
                    );
                    println!("   Interface: {}", TUN_INTERFACE);

                    match config.to_singbox_config().await {
                        Ok(singbox_config) => {
                            println!("✅ Sing-box configuration generated successfully");
                            std::fs::write("check_config.json", &singbox_config)?;
                            println!("   📁 Configuration saved to check_config.json");
                        }
                        Err(e) => {
                            eprintln!("❌ Failed to generate sing-box config: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("❌ Failed to parse URI: {}", e);
                }
            }
        }

        Commands::Test => {
            println!("🧪 Testing sing-box installation...");
            println!("🔧 Interface: {}", TUN_INTERFACE);

            let manager = create_vishera_manager();
            let singbox_path = manager.singbox_path().clone();

            if !singbox_path.exists() {
                eprintln!("❌ Sing-box not found at: {:?}", singbox_path);
                eprintln!("💡 Please ensure sing-box is placed in the resources directory");
                return Ok(());
            }

            let output = tokio::process::Command::new(&singbox_path)
                .arg("version")
                .output()
                .await;

            match output {
                Ok(output) => {
                    let version = String::from_utf8_lossy(&output.stdout);
                    println!("✅ Sing-box version: {}", version.trim());

                    // Используем реальную конфигурацию вместо тестовой
                    let test_config = VisheraConfig::create_compatible_test_config();
                    std::fs::write("test_config.json", &test_config)?;
                    println!("✅ Test configuration created");

                    // Добавляем переменные окружения для совместимости с sing-box 1.12.9
                    let check_output = tokio::process::Command::new(&singbox_path)
                        .arg("check")
                        .arg("-c")
                        .arg("test_config.json")
                        .env("ENABLE_DEPRECATED_TUN_ADDRESS_X", "true")
                        .env("ENABLE_DEPRECATED_DNS_FORMAT", "true")
                        .env("ENABLE_DEPRECATED_SPECIAL_OUTBOUNDS", "true")
                        .output()
                        .await;

                    match check_output {
                        Ok(output) => {
                            if output.status.success() {
                                println!("✅ Configuration check passed");
                            } else {
                                let error = String::from_utf8_lossy(&output.stderr);
                                eprintln!("❌ Configuration check failed: {}", error);

                                // Показываем подробности ошибки
                                if let Ok(config_content) =
                                    std::fs::read_to_string("test_config.json")
                                {
                                    println!("📋 Test configuration content:");
                                    println!("{}", config_content);
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("❌ Failed to check configuration: {}", e);
                        }
                    }

                    // Удаляем временный файл конфигурации
                    let _ = std::fs::remove_file("test_config.json");
                }
                Err(e) => {
                    eprintln!("❌ Failed to get sing-box version: {}", e);
                }
            }
        }

        Commands::GenerateCustomRules { processes } => {
            println!(
                "📝 Generating custom rule configuration for processes: {:?}",
                processes
            );
            match generate_custom_rule_config(processes) {
                Ok(_) => println!("✅ Custom rule configuration generated: custom_rule_set.json"),
                Err(e) => eprintln!("❌ Failed to generate custom rule configuration: {}", e),
            }
        }

        Commands::TestDns => {
            println!("🧪 Testing DNS servers (legacy method)...");
            match test_dns_servers().await {
                Ok(results) => {
                    println!("✅ DNS testing completed");
                    println!("Best servers: {:?}", results.get_best_servers(5));
                    println!("Fastest direct: {:?}", results.get_fastest_direct());
                    println!("Fastest proxy: {:?}", results.get_fastest_proxy());
                }
                Err(e) => eprintln!("❌ DNS testing failed: {}", e),
            }
        }

        Commands::AutoConfigureDns => {
            println!("🚀 Auto-configuring DNS servers...");
            match auto_configure_dns().await {
                Ok(scan_result) => {
                    println!("✅ DNS auto-configuration completed!");
                    println!("📊 Scan Results:");
                    println!(
                        "   Total servers scanned: {}",
                        scan_result.total_servers_scanned
                    );
                    println!("   Successful servers: {}", scan_result.successful_servers);
                    println!(
                        "   Average response time: {:.2}ms",
                        scan_result.average_response_time.as_secs_f64() * 1000.0
                    );
                    println!("   Best overall: {:?}", scan_result.best_overall);
                    println!("   Best secure (TLS/HTTPS): {:?}", scan_result.best_secure);
                    println!("   Best UDP: {:?}", scan_result.best_udp);
                }
                Err(e) => eprintln!("❌ DNS auto-configuration failed: {}", e),
            }
        }

        Commands::DnsScanResults => {
            println!("📊 Getting DNS scan results...");
            match get_dns_scan_results().await {
                Ok(scan_result) => {
                    println!("✅ DNS Scan Results:");
                    println!(
                        "   Total servers scanned: {}",
                        scan_result.total_servers_scanned
                    );
                    println!("   Successful servers: {}", scan_result.successful_servers);
                    println!(
                        "   Average response time: {:.2}ms",
                        scan_result.average_response_time.as_secs_f64() * 1000.0
                    );
                    println!("   Best overall: {:?}", scan_result.best_overall);
                    println!("   Best secure (TLS/HTTPS): {:?}", scan_result.best_secure);
                    println!("   Best UDP: {:?}", scan_result.best_udp);
                }
                Err(e) => eprintln!("❌ Failed to get DNS scan results: {}", e),
            }
        }

        Commands::GenerateDnsConfig => {
            println!("⚙️ Generating optimized DNS configuration...");
            match generate_optimized_dns_config().await {
                Ok(config) => {
                    println!("✅ Optimized DNS configuration generated");
                    std::fs::write(
                        "optimized_dns_config.json",
                        serde_json::to_string_pretty(&config).unwrap(),
                    )?;
                    println!("📁 Configuration saved to optimized_dns_config.json");
                }
                Err(e) => eprintln!("❌ Failed to generate DNS configuration: {}", e),
            }
        }

        Commands::Ping { server, port } => {
            println!("🏓 Pinging {}:{}...", server, port);
            match ping_server(&server, port).await {
                Some(latency) => {
                    println!("✅ Ping successful");
                    println!("   Server: {}:{}", server, port);
                    println!("   Latency: {} ms", latency);
                }
                None => {
                    eprintln!("❌ Ping failed to {}:{}", server, port);
                }
            }
        }

        // Database commands
        Commands::Db { command } => {
            let db_manager = get_database_manager();

            match command {
                DbCommands::CreateTestUser => {
                    println!("👤 Creating test user...");
                    let request = CreateUserRequest {
                        user_id: "test_user_123".to_string(),
                        subscription_days: 30,
                        user_key: "test_key_abc".to_string(),
                    };

                    match db_manager.create_user(request).await {
                        Ok(user) => {
                            println!("✅ Test user created successfully!");
                            println!("   User ID: {}", user.user_id);
                            println!("   Subscription until: {}", user.subscription_day_left);
                            println!("   User Key: {}", user.user_key);
                        }
                        Err(e) => eprintln!("❌ Failed to create test user: {}", e),
                    }
                }

                DbCommands::CreateUser { user_id, days, key } => {
                    println!("👤 Creating user: {}", user_id);
                    let request = CreateUserRequest {
                        user_id,
                        subscription_days: days,
                        user_key: key,
                    };

                    match db_manager.create_user(request).await {
                        Ok(user) => {
                            println!("✅ User created successfully!");
                            println!("   User ID: {}", user.user_id);
                            println!("   Subscription until: {}", user.subscription_day_left);
                            println!("   User Key: {}", user.user_key);
                        }
                        Err(e) => eprintln!("❌ Failed to create user: {}", e),
                    }
                }

                DbCommands::ListUsers => {
                    println!("📋 Listing all users...");
                    match db_manager.get_all_users().await {
                        Ok(users) => {
                            println!("✅ Found {} users:", users.len());
                            for user in users {
                                println!();
                                println!("   ┌─ User {}", user.id);
                                println!("   ├─ User ID: {}", user.user_id);
                                println!(
                                    "   ├─ Subscription: {} to {}",
                                    user.subscription_date, user.subscription_day_left
                                );
                                println!("   ├─ Key: {}", user.user_key);
                                println!(
                                    "   ├─ USA: {}",
                                    if user.usa.is_empty() {
                                        "none"
                                    } else {
                                        &user.usa
                                    }
                                );
                                println!(
                                    "   ├─ Netherlands: {}",
                                    if user.netherlands.is_empty() {
                                        "none"
                                    } else {
                                        &user.netherlands
                                    }
                                );
                                println!(
                                    "   ├─ Germany: {}",
                                    if user.germany.is_empty() {
                                        "none"
                                    } else {
                                        &user.germany
                                    }
                                );
                                println!(
                                    "   └─ Status: {}",
                                    if user.subscription_day_left
                                        >= chrono::Utc::now().naive_utc().date()
                                    {
                                        "ACTIVE"
                                    } else {
                                        "EXPIRED"
                                    }
                                );
                            }
                        }
                        Err(e) => eprintln!("❌ Failed to get users: {}", e),
                    }
                }

                DbCommands::GetUser { user_id } => {
                    println!("🔍 Getting user: {}", user_id);
                    match db_manager.get_user_by_id(&user_id).await {
                        Ok(Some(user)) => {
                            println!("✅ User found:");
                            println!("   ID: {}", user.id);
                            println!("   User ID: {}", user.user_id);
                            println!("   Subscription from: {}", user.subscription_date);
                            println!("   Subscription until: {}", user.subscription_day_left);
                            println!("   User Key: {}", user.user_key);
                            println!("   Servers:");
                            println!(
                                "     - USA: {}",
                                if user.usa.is_empty() {
                                    "none"
                                } else {
                                    &user.usa
                                }
                            );
                            println!(
                                "     - Netherlands: {}",
                                if user.netherlands.is_empty() {
                                    "none"
                                } else {
                                    &user.netherlands
                                }
                            );
                            println!(
                                "     - Germany: {}",
                                if user.germany.is_empty() {
                                    "none"
                                } else {
                                    &user.germany
                                }
                            );
                            println!(
                                "     - Finland: {}",
                                if user.finland.is_empty() {
                                    "none"
                                } else {
                                    &user.finland
                                }
                            );
                            println!(
                                "     - Serbia: {}",
                                if user.serbia.is_empty() {
                                    "none"
                                } else {
                                    &user.serbia
                                }
                            );
                            println!(
                                "     - Korea: {}",
                                if user.korea.is_empty() {
                                    "none"
                                } else {
                                    &user.korea
                                }
                            );
                            println!(
                                "     - Kazakhstan: {}",
                                if user.kazakhstan.is_empty() {
                                    "none"
                                } else {
                                    &user.kazakhstan
                                }
                            );
                            println!(
                                "     - Hong Kong: {}",
                                if user.hongkong.is_empty() {
                                    "none"
                                } else {
                                    &user.hongkong
                                }
                            );

                            let today = chrono::Utc::now().naive_utc().date();
                            if user.subscription_day_left >= today {
                                println!("   Status: ✅ ACTIVE");
                            } else {
                                println!("   Status: ❌ EXPIRED");
                            }
                        }
                        Ok(None) => println!("❌ User not found: {}", user_id),
                        Err(e) => eprintln!("❌ Error getting user: {}", e),
                    }
                }

                DbCommands::CheckSubscription { user_id } => {
                    println!("📅 Checking subscription for: {}", user_id);
                    match db_manager.check_subscription(&user_id).await {
                        Ok(valid) => {
                            if valid {
                                println!("✅ Subscription is ACTIVE");
                            } else {
                                println!("❌ Subscription is EXPIRED or user not found");
                            }
                        }
                        Err(e) => eprintln!("❌ Error checking subscription: {}", e),
                    }
                }

                DbCommands::TestConnection => {
                    println!("🔗 Testing database connection...");
                    match db_manager.check_connection().await {
                        Ok(true) => println!("✅ Database connection successful!"),
                        Ok(false) => println!("❌ Database connection failed"),
                        Err(e) => eprintln!("❌ Database connection error: {}", e),
                    }
                }

                DbCommands::UpdateUserServers {
                    user_id,
                    usa,
                    netherlands,
                    germany,
                    finland,
                    serbia,
                    korea,
                    kazakhstan,
                    hongkong,
                } => {
                    println!("🔄 Updating servers for user: {}", user_id);
                    let request = UpdateUserRequest {
                        user_id,
                        subscription_days: None,
                        user_key: None,
                        usa,
                        netherlands,
                        germany,
                        finland,
                        serbia,
                        korea,
                        kazakhstan,
                        hongkong,
                    };

                    match db_manager.update_user(request).await {
                        Ok(user) => {
                            println!("✅ User servers updated successfully!");
                            println!("   User ID: {}", user.user_id);
                            println!(
                                "   USA: {}",
                                if user.usa.is_empty() {
                                    "none"
                                } else {
                                    &user.usa
                                }
                            );
                            println!(
                                "   Netherlands: {}",
                                if user.netherlands.is_empty() {
                                    "none"
                                } else {
                                    &user.netherlands
                                }
                            );
                            println!(
                                "   Germany: {}",
                                if user.germany.is_empty() {
                                    "none"
                                } else {
                                    &user.germany
                                }
                            );
                        }
                        Err(e) => eprintln!("❌ Failed to update user servers: {}", e),
                    }
                }

                DbCommands::DeleteUser { user_id } => {
                    println!("🗑️ Deleting user: {}", user_id);
                    match db_manager.delete_user(&user_id).await {
                        Ok(true) => println!("✅ User deleted successfully"),
                        Ok(false) => println!("❌ User not found"),
                        Err(e) => eprintln!("❌ Error deleting user: {}", e),
                    }
                }

                DbCommands::GetUserServers { user_id } => {
                    println!("🌐 Getting servers for user: {}", user_id);
                    match db_manager.get_user_servers(&user_id).await {
                        Ok(servers) => {
                            if servers.is_empty() {
                                println!("❌ No servers configured for this user");
                            } else {
                                println!("✅ Available servers:");
                                for (location, server) in servers {
                                    println!("   - {}: {}", location, server);
                                }
                            }
                        }
                        Err(e) => eprintln!("❌ Error getting user servers: {}", e),
                    }
                }
            }
        }

        // Authentication commands
        Commands::Auth { command } => {
            let auth_manager = get_auth_manager();

            match command {
                AuthCommands::Login { user_key } => {
                    println!("🔐 Authenticating with user key...");
                    match auth_manager.authenticate_for_cli(&user_key).await {
                        Ok(session) => {
                            println!("✅ Authentication successful!");
                            println!("   User ID: {}", session.user_id);
                            println!(
                                "   Subscription valid until: {}",
                                session.subscription_valid_until
                            );
                            println!("   Authenticated at: {}", session.authenticated_at);
                            println!("   Available locations:");
                            if !session.servers.usa.is_empty() {
                                println!("     - USA");
                            }
                            if !session.servers.netherlands.is_empty() {
                                println!("     - Netherlands");
                            }
                            if !session.servers.germany.is_empty() {
                                println!("     - Germany");
                            }
                            if !session.servers.finland.is_empty() {
                                println!("     - Finland");
                            }
                            if !session.servers.serbia.is_empty() {
                                println!("     - Serbia");
                            }
                            if !session.servers.korea.is_empty() {
                                println!("     - Korea");
                            }
                            if !session.servers.kazakhstan.is_empty() {
                                println!("     - Kazakhstan");
                            }
                            if !session.servers.hongkong.is_empty() {
                                println!("     - Hong Kong");
                            }
                        }
                        Err(e) => eprintln!("❌ Authentication failed: {}", e),
                    }
                }

                AuthCommands::Session => {
                    println!("📋 Getting current session...");
                    match auth_manager.get_current_session().await {
                        Some(session) => {
                            println!("✅ Active session found:");
                            println!("   User ID: {}", session.user_id);
                            println!(
                                "   Subscription valid until: {}",
                                session.subscription_valid_until
                            );
                            println!("   Authenticated at: {}", session.authenticated_at);
                        }
                        None => println!("❌ No active session"),
                    }
                }

                AuthCommands::Validate => {
                    println!("🔍 Validating current session...");
                    match auth_manager.validate_session().await {
                        Ok(session) => {
                            println!("✅ Session is valid");
                            println!("   User ID: {}", session.user_id);
                            println!(
                                "   Subscription valid until: {}",
                                session.subscription_valid_until
                            );
                        }
                        Err(e) => eprintln!("❌ Session validation failed: {}", e),
                    }
                }

                AuthCommands::Logout => {
                    println!("🚪 Logging out...");
                    // Обрабатываем Result чтобы избежать предупреждения
                    if let Err(e) = auth_manager.logout().await {
                        eprintln!("❌ Logout failed: {}", e);
                    } else {
                        println!("✅ Logged out successfully");
                    }
                }

                AuthCommands::Locations => {
                    println!("🌐 Getting available locations...");
                    match auth_manager.get_available_locations().await {
                        Ok(locations) => {
                            if locations.is_empty() {
                                println!("❌ No locations available");
                            } else {
                                println!("✅ Available locations:");
                                for (location, uri) in locations {
                                    println!(
                                        "   - {}: {}",
                                        location,
                                        if uri.is_empty() {
                                            "not configured"
                                        } else {
                                            "available"
                                        }
                                    );
                                }
                            }
                        }
                        Err(e) => eprintln!("❌ Failed to get locations: {}", e),
                    }
                }

                AuthCommands::Refresh => {
                    println!("🔄 Refreshing user data...");
                    match auth_manager.refresh_user_data().await {
                        Ok(session) => {
                            println!("✅ User data refreshed");
                            println!("   User ID: {}", session.user_id);
                            println!(
                                "   Subscription valid until: {}",
                                session.subscription_valid_until
                            );
                        }
                        Err(e) => eprintln!("❌ Failed to refresh user data: {}", e),
                    }
                }

                AuthCommands::Connect { location, mode } => {
                    println!(
                        "🔌 Connecting to location: {} with mode: {:?}",
                        location, mode
                    );

                    match auth_manager.check_location_access(&location).await {
                        Ok(server_uri) => {
                            println!("✅ Location available, connecting...");

                            // Используем прямой вызов менеджера вместо quick_connect
                            let manager = get_vishera_manager();
                            match VisheraConfig::from_vless_uri(&server_uri).await {
                                Ok(config) => {
                                    let manager_guard = manager.lock().await;
                                    let result = manager_guard.start(config, mode).await;

                                    match result {
                                        Ok(status) => {
                                            println!("✅ Connected successfully to {}", location);
                                            println!("   PID: {}", status.pid.unwrap_or(0));
                                            println!("   Running: {}", status.running);
                                        }
                                        Err(e) => {
                                            eprintln!("❌ Failed to connect: {}", e);
                                        }
                                    }
                                }
                                Err(e) => {
                                    eprintln!("❌ Failed to parse server URI: {}", e);
                                }
                            }
                        }
                        Err(e) => eprintln!("❌ Cannot connect to location {}: {}", location, e),
                    }
                }

                AuthCommands::Subscription => {
                    println!("📅 Getting subscription information...");
                    match auth_manager.get_subscription_info().await {
                        Ok((today, valid_until, days_left)) => {
                            println!("✅ Subscription information:");
                            println!("   Today: {}", today);
                            println!("   Valid until: {}", valid_until);
                            println!("   Days left: {}", days_left);
                            if days_left > 0 {
                                println!("   Status: ✅ ACTIVE");
                            } else {
                                println!("   Status: ❌ EXPIRED");
                            }
                        }
                        Err(e) => eprintln!("❌ Failed to get subscription info: {}", e),
                    }
                }
            }
        }

        Commands::Diagnostics => {
            println!("🔍 Running diagnostics...");

            println!("📊 Backend initialized: {}", is_backend_initialized());
            println!("📊 Database manager: {}", DATABASE_MANAGER.get().is_some());
            println!("📊 Auth manager: {}", AUTH_MANAGER.get().is_some());
            println!("📊 Vishera manager: {}", VISHERA_MANAGER.get().is_some());

            // Проверяем сессии
            let session_manager = SessionManager::new();
            if let Ok(Some(session)) = session_manager.load_session() {
                println!("✅ CLI session found for user: {}", session.user_key);
                println!("   Authenticated at: {}", session.authenticated_at);
            } else {
                println!("❌ No CLI session found");
            }

            // Проверяем статус Vishera
            let status = get_status().await;
            println!("📊 Vishera status: {}", status.running);
            println!("📊 Vishera PID: {:?}", status.pid);

            // Проверяем наличие sing-box
            let manager = create_vishera_manager();
            let singbox_path = manager.singbox_path();
            println!("📊 Sing-box path: {:?}", singbox_path);
            println!("📊 Sing-box exists: {}", singbox_path.exists());

            // Дополнительная диагностика
            println!("📊 Manager state: {}", debug_manager_state().await);
        }
    }

    Ok(())
}
