import { useState, useCallback, useEffect } from "react"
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
}

export const useConnectionKey = (): UseConnectionKeyReturn => {
  const [storedKey, setStoredKey] = useLocalStorageState<string>("connectionKey", "")
  const [tempKey, setTempKey] = useState<string>(storedKey)
  const [error, setError] = useState<string>("")
  const [isLoggingOut, setIsLoggingOut] = useState(false)

  const { login, logout, user, loading: authLoading } = useAuth()

  // Автоматический логин при наличии сохраненного ключа
  useEffect(() => {
    const autoLogin = async () => {
      if (storedKey && storedKey.trim() && !user) {
        try {
          await login(storedKey)
        } catch (err) {
          // При ошибке авто-логина очищаем сохраненный ключ
          setStoredKey("")
          setTempKey("")
        }
      }
    }

    autoLogin()
  }, [storedKey, user, login, setStoredKey])

  const handleLogin = useCallback(async () => {
    if (!tempKey.trim()) {
      setError("emptyKeyError") // Будет переведено через i18n
      return
    }

    try {
      await login(tempKey)
      setStoredKey(tempKey)
      setError("")
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : "authenticationFailed"
      setError(errorMessage)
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
      const errorMessage = err instanceof Error ? err.message : "logoutFailed"
      setError(errorMessage)
    } finally {
      setIsLoggingOut(false)
    }
  }, [logout, setStoredKey])

  const handleKeyChange = useCallback(
    (key: string) => {
      setTempKey(key)
      // Очищаем ошибку при вводе нового текста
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
    isLoading: authLoading,
  }
}
