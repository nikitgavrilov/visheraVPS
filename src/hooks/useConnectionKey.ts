// C:\Projects\current\Vishera\src\hooks\useConnectionKey.ts

import { useState, useCallback, useEffect } from "react"
import { useNavigate } from "react-router-dom"
import { useAuth } from "./tauri/useAuth"
import { useLocalStorageState } from "./useLocalStorage"

interface UseConnectionKeyReturn {
  tempKey: string
  setTempKey: (key: string) => void
  error: string
  setError: (error: string) => void
  isLoggingOut: boolean
  handleLogin: () => Promise<void>
  handleLogout: () => Promise<void>
  handleKeyChange: (key: string) => void
  storedKey: string
  isLoading: boolean
  isAuthenticated: boolean
}

export const useConnectionKey = (): UseConnectionKeyReturn => {
  const [storedKey, setStoredKey] = useLocalStorageState<string>("connectionKey", "")
  const [tempKey, setTempKey] = useState<string>(storedKey)
  const [error, setError] = useState<string>("")
  const [isLoggingOut, setIsLoggingOut] = useState(false)
  const [isLocalLoading, setIsLocalLoading] = useState(false)

  const navigate = useNavigate()
  const { login, logout, user, isAuthenticated } = useAuth()

  // Синхронизация (если мы уже вошли)
  useEffect(() => {
    if (isLoggingOut || isLocalLoading) return

    if (isAuthenticated && user?.user_key) {
      if (tempKey !== user.user_key) {
        setTempKey(user.user_key)
      }
      if (storedKey !== user.user_key) {
        setStoredKey(user.user_key)
      }
    }
  }, [isAuthenticated, user, storedKey, tempKey, setStoredKey, isLoggingOut, isLocalLoading])

  // Авто-логин
  useEffect(() => {
    const autoLogin = async () => {
      if (
        storedKey &&
        storedKey.trim() &&
        !isAuthenticated &&
        !user &&
        !isLoggingOut &&
        !isLocalLoading
      ) {
        if (error) return

        setIsLocalLoading(true)
        try {
          await login(storedKey)
        } catch (err) {
          // ignore
        } finally {
          setIsLocalLoading(false)
        }
      }
    }
    autoLogin()
  }, [storedKey, isAuthenticated, user, login, isLoggingOut, isLocalLoading, error])

  // 3. ВХОД (LOGIN) С НОВОЙ ВАЛИДАЦИЕЙ
  const handleLogin = useCallback(async () => {
    const cleanKey = tempKey.trim()

    // --- ВАЛИДАЦИЯ ---

    // 1. Проверка на пустоту
    if (!cleanKey) {
      setError("validateKey.emptyString") // Используем ключ из i18n
      return
    }

    // 2. Проверка длины (ровно 16 символов)
    if (cleanKey.length !== 16) {
      setError("validateKey.keyMustHave") // Используем ключ из i18n
      return
    }

    // 3. (Опционально) Проверка символов (латиница и цифры)
    // Regex проверяет, есть ли символы, которые НЕ входят в диапазоны a-z, A-Z, 0-9
    const keyRegex = /^[a-zA-Z0-9]+$/
    if (!keyRegex.test(cleanKey)) {
      setError("validateKey.invalidChars")
      return
    }

    setIsLocalLoading(true)
    setError("")

    try {
      await login(cleanKey)

      setStoredKey(cleanKey)
      sessionStorage.removeItem("skipLockScreen")

      setTimeout(() => {
        navigate("/")
      }, 0)
    } catch (err) {
      console.error("Login error:", err)
      // Здесь можно вернуть просто ключ ошибки сервера, или сообщение
      let msg = "authenticationFailed" // Добавьте это в i18n, если нужно, или используйте дефолт
      if (err instanceof Error) msg = err.message

      setError(msg)
    } finally {
      setIsLocalLoading(false)
    }
  }, [tempKey, login, setStoredKey, navigate])

  // 4. ВЫХОД (LOGOUT)
  const handleLogout = useCallback(async () => {
    try {
      setIsLoggingOut(true)
      window.localStorage.removeItem("connectionKey")
      setStoredKey("")
      setTempKey("")
      setError("")

      sessionStorage.setItem("skipLockScreen", "true")

      await logout()
      navigate("/")
    } catch (err) {
      let msg = "logoutFailed"
      if (typeof err === "string") msg = err
      else if (err instanceof Error) msg = err.message
      setError(msg)
    } finally {
      setTimeout(() => setIsLoggingOut(false), 500)
    }
  }, [logout, setStoredKey, navigate])

  const handleKeyChange = useCallback(
    (key: string) => {
      setTempKey(key)
      if (error) {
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
    isAuthenticated,
  }
}
