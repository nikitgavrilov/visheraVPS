import { useState, useEffect, useCallback } from "react"
import {
  authenticateUser,
  getUserSession,
  validateSession,
  logoutUser,
  UserSession,
} from "./../../config/tauri.commands.config"

export const useAuth = () => {
  const [user, setUser] = useState<UserSession | null>(null)
  const [loading, setLoading] = useState(true)
  const [authError, setAuthError] = useState<string | null>(null)

  // Загрузка сессии при монтировании
  useEffect(() => {
    loadUserSession()
  }, [])

  const loadUserSession = useCallback(async () => {
    try {
      setLoading(true)
      const session = await getUserSession()
      setUser(session)
    } catch (err) {
      console.error("Failed to load user session:", err)
    } finally {
      setLoading(false)
    }
  }, [])

  const login = useCallback(async (userKey: string) => {
    try {
      setLoading(true)
      setAuthError(null)
      const session = await authenticateUser(userKey)
      setUser(session)
      return session
    } catch (err) {
      const error = err instanceof Error ? err.message : "Authentication failed"
      setAuthError(error)
      throw err
    } finally {
      setLoading(false)
    }
  }, [])

  const logout = useCallback(async () => {
    try {
      console.log("🚪 [useAuth] Starting logout process")
      await logoutUser()
      setUser(null)
      console.log("✅ [useAuth] Logout completed successfully")
    } catch (err) {
      const error = err instanceof Error ? err.message : "Logout failed"
      setAuthError(error)
      console.error("❌ [useAuth] Logout failed:", err)
      throw err
    }
  }, [])

  const validate = useCallback(async () => {
    try {
      const session = await validateSession()
      setUser(session)
      return session
    } catch (err) {
      setUser(null)
      throw err
    }
  }, [])

  const clearError = useCallback(() => {
    setAuthError(null)
  }, [])

  return {
    user,
    loading,
    error: authError,
    isAuthenticated: !!user,
    login,
    logout,
    validate,
    clearError,
  }
}
