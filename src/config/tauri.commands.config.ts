// src/config/tauri.commands.config.ts
import { invoke } from "@tauri-apps/api/core"

export interface ConnectRequest {
  uri: string
  mode: string
}

export interface VisheraStatus {
  running: boolean
  pid?: number
  connected: boolean
  interface?: string
  diagnostics?: string
}

export type ConnectionMode = "global" | "custom ru" | "custom"

// ОБНОВЛЕНО: Структура сессии соответствует полям JSON из auth.rs (serde rename)
export interface UserSession {
  id: number // Добавлено
  user_id: string
  user_key: string
  // rename из auth.rs: "subscription_start" -> "subscription_date"
  subscription_date: string
  // rename из auth.rs: "subscription_valid_until" -> "subscription_day_left"
  subscription_day_left: string
  servers: Record<string, string>
  authenticated_at: string
}

// ОБНОВЛЕНО: Структура для get_subscription_info (совпадает с Rust SubscriptionInfo)
export interface SubscriptionInfo {
  user_id: string
  subscription_date: string // string в Rust
  subscription_day_left: string // string в Rust
  days_remaining: number // i64 в Rust
  is_active: boolean
  total_duration: number
  today: string
}

// Короткая версия статуса подписки (из команды check_subscription_status)
export interface SubscriptionStatusResult {
  is_active: boolean
  days_remaining: number
  valid_until: string
  today: string
}

export interface DnsScanResult {
  best_overall: string[]
  best_secure: string[]
  best_udp: string[]
  total_servers_scanned: number
  successful_servers: number
  average_response_time: number
  scan_timestamp: string
}

// --- Commands ---

// Получить детальную инфу по подписке (структура из auth.rs)
export const getSubscriptionInfo = (): Promise<SubscriptionInfo> => invoke("get_subscription_info")

// Простая проверка статуса (активна или нет)
export const checkSubscriptionStatus = (): Promise<SubscriptionStatusResult> =>
  invoke("check_subscription_status")

export const forceSubscriptionCheck = (): Promise<boolean> => invoke("force_subscription_check")

export const connect = (uri: string, mode: ConnectionMode): Promise<VisheraStatus> =>
  invoke("connect", { uri, mode })

export const disconnect = (): Promise<VisheraStatus> => invoke("disconnect")
export const getAppStatus = (): Promise<VisheraStatus> => invoke("get_app_status")

export const authenticateUser = (userKey: string): Promise<UserSession> =>
  invoke("authenticate_user", { userKey })

export const getUserSession = (): Promise<UserSession | null> => invoke("get_user_session")
export const validateSession = (): Promise<UserSession> => invoke("validate_session")
export const logoutUser = (): Promise<boolean> => invoke("logout_user")

// Возвращает Tuple [Название страны, ID локации/Ключ мапы]
export const getAvailableLocations = (): Promise<[string, string][]> =>
  invoke("get_available_locations")

export const connectToLocation = (location: string, mode: ConnectionMode): Promise<VisheraStatus> =>
  invoke("connect_to_location", { location, mode })

// DNS и другие команды
export const autoDnsConfigure = (): Promise<DnsScanResult> => invoke("auto_dns_configure")
export const generateDnsConfig = (): Promise<any> => invoke("generate_dns_config")
export const pingServerEndpoint = (server: string, port: number): Promise<number | null> =>
  invoke("ping_server_endpoint", { server, port })
export const healthCheck = (): Promise<boolean> => invoke("health_check")

// NEW: Проверка прав администратора
export const isProcessElevated = (): Promise<boolean> => invoke("is_process_elevated")

export const generateAdvancedRuleConfig = (
  processNames: string[],
  customProcessNames: string[],
  domains: string[],
  ipCidrs: string[]
): Promise<boolean> =>
  invoke("generate_advanced_rule_config", {
    processNames,
    customProcessNames,
    domains,
    ipCidrs,
  })
