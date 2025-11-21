// C:\Projects\current\Vishera\src\hooks\useConnectionKey.ts

import { useState, useCallback, useEffect } from "react"
import { useAuth } from "./tauri/useAuth"
import { useLocalStorageState } from "./useLocalStorage"

interface UseConnectionKeyReturn {
  tempKey: string
  setTempKey: (key: string) => void
  error: string
  setError: (error: string) => void
  isLoggingOut: boolean
  // Возвращаем Promise<boolean>, чтобы UI знал, делать редирект или нет
  handleLogin: () => Promise<boolean>
  handleLogout: () => Promise<void>
  handleKeyChange: (key: string) => void
  storedKey: string
  isLoading: boolean
}

export const useConnectionKey = (): UseConnectionKeyReturn => {
  const [storedKey, setStoredKey] = useLocalStorageState<string>("connectionKey", "")
  const [tempKey, setTempKey] = useState<string>(storedKey)
  const [error, setError] = useState<string>("")
  const [isLoggingOut, setIsLoggingOut] = useState(false)
  const [isLocalLoading, setIsLocalLoading] = useState(false)

  const { login, logout, user } = useAuth()

  useEffect(() => {
    const autoLogin = async () => {
      if (storedKey && storedKey.trim() && !user) {
        setIsLocalLoading(true)
        try {
          await login(storedKey)
        } catch (err) {
          setStoredKey("")
          setTempKey("")
        } finally {
          setIsLocalLoading(false)
        }
      }
    }
    autoLogin()
  }, [storedKey, user, login, setStoredKey])

  const handleLogin = useCallback(async (): Promise<boolean> => {
    if (!tempKey.trim()) {
      setError("emptyKeyError")
      return false
    }

    setIsLocalLoading(true)
    try {
      await login(tempKey)
      setStoredKey(tempKey)
      setError("")
      return true // Успех
    } catch (err) {
      let msg = "authenticationFailed"
      if (typeof err === "string") msg = err
      else if (err instanceof Error) msg = err.message
      setError(msg)
      return false // Ошибка
    } finally {
      setIsLocalLoading(false)
    }
  }, [tempKey, login, setStoredKey])

  const handleLogout = useCallback(async () => {
    try {
      setIsLoggingOut(true)
      await logout()
      setStoredKey("")
      setTempKey("")
      setError("")
    } catch (err) {
      let msg = "logoutFailed"
      if (typeof err === "string") msg = err
      else if (err instanceof Error) msg = err.message
      setError(msg)
    } finally {
      setIsLoggingOut(false)
    }
  }, [logout, setStoredKey])

  const handleKeyChange = useCallback(
    (key: string) => {
      setTempKey(key)
      if (error && key.trim()) {
        setError("")
      }
    },
    [error]
  )

  return {
    tempKey,
    setTempKey,
    error,
    setError,
    isLoggingOut,
    handleLogin,
    handleLogout,
    handleKeyChange,
    storedKey,
    isLoading: isLocalLoading,
  }
}
