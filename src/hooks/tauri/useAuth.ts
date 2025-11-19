// C:\Projects\current\Vishera\src\hooks\tauri\useAuth.ts

import { useCallback, useEffect, useRef } from "react"
import { authenticateUser, getUserSession, logoutUser } from "./../../config/tauri.commands.config"
import { useAppDispatch, useAppSelector } from "../../store/hooks"
import { authStart, authSuccess, authFailure, logoutSuccess } from "../../store/slices/auth.slice"

export const useAuth = () => {
  const dispatch = useAppDispatch()
  const { user, isAuthenticated, loading, error, initialized } = useAppSelector(state => state.auth)

  const initCalled = useRef(false)

  const initSession = useCallback(async () => {
    if (!initialized) {
      dispatch(authStart())
    }

    try {
      const storedKeyJson = localStorage.getItem("connectionKey")

      if (storedKeyJson) {
        const storedKey = JSON.parse(storedKeyJson)
        if (storedKey && typeof storedKey === "string" && storedKey.trim()) {
          const session = await authenticateUser(storedKey)
          dispatch(authSuccess(session))
          return
        }
      }

      const session = await getUserSession()
      if (session) {
        dispatch(authSuccess(session))
      } else {
        dispatch(authFailure("No active session"))
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : "Session restoration failed"
      dispatch(authFailure(msg))
    }
  }, [dispatch, initialized])

  useEffect(() => {
    if (!initCalled.current) {
      initCalled.current = true
      initSession()
    }
  }, [initSession])

  const login = useCallback(
    async (userKey: string) => {
      try {
        dispatch(authStart())
        const session = await authenticateUser(userKey)
        dispatch(authSuccess(session))
        return session
      } catch (err) {
        const error = err instanceof Error ? err.message : "Authentication failed"
        dispatch(authFailure(error))
        throw err
      }
    },
    [dispatch]
  )

  const logout = useCallback(async () => {
    try {
      await logoutUser()
      dispatch(logoutSuccess())
    } catch (err) {
      console.error("Logout failed:", err)
      dispatch(logoutSuccess())
    }
  }, [dispatch])

  const validate = useCallback(async () => {
    try {
      const session = await getUserSession()
      if (session) {
        dispatch(authSuccess(session))
      }
      return session
    } catch (err) {
      dispatch(logoutSuccess())
      throw err
    }
  }, [dispatch])

  return {
    user,
    loading,
    error,
    isAuthenticated,
    initialized, // <--- ДОБАВЛЕНО
    login,
    logout,
    validate,
    clearError: () => {},
  }
}
