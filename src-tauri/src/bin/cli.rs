use clap::{Parser, Subcommand};
use std::path::PathBuf;
use vishera_lib::{
    get_auth_manager, init_vishera_backend, is_backend_initialized, RoutingMode, VisheraError,
};

#[derive(Parser)]
#[command(name = "Vishera Client")]
#[command(about = "CLI Vishera client with database support", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Connect {
        #[arg(long)]
        uri: String,
        #[arg(short, long, default_value = "global")]
        mode: RoutingMode,
        #[arg(long)]
        custom_rules: Option<PathBuf>,
    },
    Disconnect,
    Status,
    Check {
        #[arg(long)]
        uri: String,
    },
    Test,
    GenerateAdvancedRules {
        #[arg(short, long)]
        processes: Option<Vec<String>>,
        #[arg(short, long)]
        custom_processes: Option<Vec<String>>,
        #[arg(short, long)]
        domains: Option<Vec<String>>,
        #[arg(short, long)]
        ip_cidrs: Option<Vec<String>>,
    },
    AutoConfigureDns,
    DnsScanResults,
    GenerateDnsConfig,
    Ping {
        #[arg(long)]
        server: String,
        #[arg(short, long, default_value = "443")]
        port: u16,
    },
    Db {
        #[command(subcommand)]
        command: DbCommands,
    },
    Auth {
        #[command(subcommand)]
        command: AuthCommands,
    },
    Diagnostics,
}

#[derive(Subcommand)]
enum DbCommands {
    GetUser {
        #[arg(long)]
        user_id: String,
    },
    CheckSubscription {
        #[arg(long)]
        user_id: String,
    },
    TestConnection,
    GetUserServers {
        #[arg(long)]
        user_id: String,
    },
}

#[derive(Subcommand)]
enum AuthCommands {
    Login {
        #[arg(long)]
        user_key: String,
    },
    Session,
    Validate,
    Logout,
    Locations,
    Refresh,
    Connect {
        #[arg(long)]
        location: String,
        #[arg(short, long, default_value = "global")]
        mode: RoutingMode,
    },
    Subscription,
}

#[tokio::main]
async fn main() -> Result<(), VisheraError> {
    env_logger::init();

    log::info!("🔧 Initializing Vishera backend...");
    match init_vishera_backend().await {
        Ok(()) => log::info!("✅ Backend initialized successfully"),
        Err(e) => {
            log::warn!("⚠️ Backend initialization warning: {}, continuing...", e);
        }
    }

    let cli = Cli::parse();

    // Для команд работы с БД и Аутентификацией проверяем статус инициализации
    match &cli.command {
        Commands::Auth { command: _ } | Commands::Db { command: _ } => {
            if !is_backend_initialized() {
                eprintln!("❌ Backend not properly initialized. Please check database connection and try again.");
                return Ok(());
            }
        }
        _ => {}
    }

    match cli.command {
        Commands::Auth { command } => {
            let auth_manager = get_auth_manager();

            match command {
                AuthCommands::Login { user_key } => {
                    println!("🔐 Authenticating with user key...");
                    match auth_manager.authenticate(&user_key).await {
                        Ok(session) => {
                            println!("✅ Authentication successful!");
                            println!("   User ID: {}", session.user_id);
                            println!(
                                "   Subscription valid until: {}",
                                session.subscription_valid_until
                            );
                            println!("   Authenticated at: {}", session.authenticated_at);

                            // Проверяем статус подписки
                            if let Err(VisheraError::SubscriptionExpired) =
                                auth_manager.check_subscription_status().await
                            {
                                println!("❌ Subscription expired!");
                            } else {
                                println!("✅ Subscription active");
                            }

                            // Показываем доступные локации
                            let available_locations: Vec<_> = session
                                .servers
                                .iter()
                                .filter(|(_, uri)| !uri.is_empty())
                                .collect();

                            if !available_locations.is_empty() {
                                println!("   Available locations:");
                                for (location, _) in available_locations {
                                    println!("     - {}", location);
                                }
                            } else {
                                println!("   No locations available");
                            }
                        }
                        Err(VisheraError::SubscriptionExpired) => {
                            eprintln!("❌ Authentication failed: Subscription expired");
                            // Автоматически очищаем сессию
                            let _ = auth_manager.logout().await;
                        }
                        Err(e) => eprintln!("❌ Authentication failed: {}", e),
                    }
                }
                AuthCommands::Logout => match auth_manager.logout().await {
                    Ok(_) => println!("✅ Logged out successfully"),
                    Err(e) => eprintln!("❌ Logout failed: {}", e),
                },
                AuthCommands::Session => {
                    if let Some(session) = auth_manager.get_current_session().await {
                        println!("Session active for user: {}", session.user_id);
                    } else {
                        println!("No active session");
                    }
                }
                // Добавить остальные команды аутентификации по аналогии...
                _ => println!("Command not implemented yet"),
            }
        }
        // Добавить обработку остальных основных команд...
        Commands::Status => {
            // Поскольку get_status возвращает struct, выведем простой текст
            let status = vishera_lib::get_status().await;
            println!("VPN Status:");
            println!("  Running: {}", status.running);
            println!("  Connected: {}", status.connected);
            println!("  Interface: {:?}", status.interface);
            println!("  State: {:?}", status.state);
        }
        _ => println!("This command is not fully implemented in CLI migration yet."),
    }

    Ok(())
}
