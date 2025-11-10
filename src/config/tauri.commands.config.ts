import { invoke } from "@tauri-apps/api/core"

export interface ConnectRequest {
  uri: string
  mode: string
}

export interface PingRequest {
  server: string
  port: number
}

export interface VisheraStatus {
  running: boolean
  pid?: number
  connected: boolean
  interface?: string
  diagnostics?: string
}

export type ConnectionMode = "global" | "rule" | "custom"

export interface UserSession {
  user_id: string
  user_key: string
  subscription_valid_until: string
  servers: Record<string, string> // Изменено на динамическую хэш-мапу
  authenticated_at: string
}

// Удаляем старый интерфейс UserServers, так как теперь используется Record<string, string>
// export interface UserServers {
//   usa: string
//   netherlands: string
//   germany: string
//   finland: string
//   serbia: string
//   korea: string
//   kazakhstan: string
//   hongkong: string
// }

export interface DnsTestResults {
  servers: Record<string, string>
  best_servers: string[]
  fastest_direct: string[]
  fastest_proxy: string[]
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

export interface CacheStats {
  total_entries: number
  max_entries: number
}

export interface CustomRuleRequest {
  processNames: string[]
  customProcessNames: string[]
  domains: string[]
  ipCidrs: string[]
}

// Команда для генерации advanced rule config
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

// Основные команды подключения
export const connect = (uri: string, mode: string): Promise<VisheraStatus> =>
  invoke("connect", { uri, mode })

export const disconnect = (): Promise<VisheraStatus> => invoke("disconnect")

export const getAppStatus = (): Promise<VisheraStatus> => invoke("get_app_status")

// Аутентификация и пользователи
export const authenticateUser = (userKey: string): Promise<UserSession> =>
  invoke("authenticate_user", { userKey })

export const getUserSession = (): Promise<UserSession | null> => invoke("get_user_session")

export const validateSession = (): Promise<UserSession> => invoke("validate_session")

export const logoutUser = (): Promise<boolean> => invoke("logout_user")

export const getAvailableLocations = (): Promise<[string, string][]> =>
  invoke("get_available_locations")

export const connectToLocation = (location: string, mode: string): Promise<VisheraStatus> =>
  invoke("connect_to_location", { location, mode })

export const getSubscriptionInfo = (): Promise<[string, string, number]> =>
  invoke("get_subscription_info")

// DNS команды
export const testDns = (): Promise<DnsTestResults> => invoke("test_dns")

export const autoDnsConfigure = (): Promise<DnsScanResult> => invoke("auto_dns_configure")

export const quickDnsScan = (): Promise<DnsScanResult> => invoke("quick_dns_scan")

export const generateDnsConfig = (): Promise<any> => invoke("generate_dns_config")

export const clearDnsCache = (): Promise<boolean> => invoke("clear_dns_cache")

export const getDnsCacheStats = (): Promise<CacheStats> => invoke("get_dns_cache_stats")

// Сетевые команды
export const pingServerEndpoint = (server: string, port: number): Promise<number | null> =>
  invoke("ping_server_endpoint", { server, port })

export const healthCheck = (): Promise<boolean> => invoke("health_check")

// Команды управления правилами
export const generateRuleConfig = (processNames: string[]): Promise<boolean> =>
  invoke("generate_rule_config", { processNames })

// Экспорт всех команд для удобного импорта
export default {
  connect,
  disconnect,
  getAppStatus,
  authenticateUser,
  getUserSession,
  validateSession,
  logoutUser,
  getAvailableLocations,
  connectToLocation,
  getSubscriptionInfo,
  testDns,
  autoDnsConfigure,
  quickDnsScan,
  generateDnsConfig,
  clearDnsCache,
  getDnsCacheStats,
  pingServerEndpoint,
  healthCheck,
  generateRuleConfig,
}