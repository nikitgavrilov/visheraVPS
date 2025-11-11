import React, { useState, useEffect, useCallback } from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import InputKey from "../../components/parts/connection-key/InputKey/InputKey"
import { useNavigate } from "react-router-dom"
import useLocalStorageState from "../../hooks/useLocalStorage"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../hooks/tauri/useAuth"
import { useConnection } from "../../hooks/tauri/useConnection"
import { useAppStatus } from "../../hooks/tauri/useAppStatus"
import styles from "./ConnectionKey.module.scss"

const ConnectionKey: React.FC = () => {
  const [storedKey, setStoredKey] = useLocalStorageState<string>("connectionKey", "")
  const [tempKey, setTempKey] = useState<string>(storedKey)
  const [error, setError] = useState<string>("")
  const [isLoggingOut, setIsLoggingOut] = useState(false)
  const navigate = useNavigate()
  const { t } = useTranslation()

  const { login, logout, user, loading: authLoading } = useAuth()
  const { disconnect } = useConnection()
  const { status } = useAppStatus()

  // Автоматический логин при наличии сохраненного ключа
  useEffect(() => {
    const autoLogin = async () => {
      if (storedKey && storedKey.trim() && !user) {
        try {
          await login(storedKey)
        } catch (err) {
          setStoredKey("")
          setTempKey("")
        }
      }
    }

    autoLogin()
  }, [storedKey, user, login, setStoredKey])

  const handleDone = useCallback(async () => {
    if (!tempKey.trim()) {
      setError("Вы пытаетесь отправить пустую строку")
      return
    }

    try {
      await login(tempKey)
      setStoredKey(tempKey)
      navigate("/")
    } catch (err) {
      setError(err instanceof Error ? err.message : "Authentication failed")
    }
  }, [tempKey, login, setStoredKey, navigate])

  const handleLogout = useCallback(async () => {
    try {
      setIsLoggingOut(true)

      // Если есть активное подключение, сначала отключаемся
      if (status?.connected) {
        console.log("🔌 Disconnecting before logout...")
        await disconnect()
      }

      await logout()
      setStoredKey("")
      setTempKey("")
      setError("")
      console.log("✅ Logout completed successfully")
    } catch (err) {
      console.error("❌ Logout failed:", err)
      setError(err instanceof Error ? err.message : "Logout failed")
    } finally {
      setIsLoggingOut(false)
    }
  }, [logout, disconnect, status, setStoredKey])

  const handleChange = useCallback(
    (item: string) => {
      setTempKey(item)
      if (error && item.trim()) {
        setError("")
      }
    },
    [error]
  )

  // Определяем, нужно ли показывать кнопку logout
  const shouldShowLogout = user && storedKey && storedKey.trim()

  return (
    <main>
      <Navigation
        title={t("connectionKey")}
        onDone={handleDone}
        disabled={authLoading}
      />
      <InputKey
        value={tempKey}
        onChange={handleChange}
        error={error}
        disabled={authLoading}
      />

      {/* Кнопка выхода - показываем только когда пользователь аутентифицирован И есть сохраненный ключ */}
      {shouldShowLogout && (
        <div className={styles.logoutSection}>
          <button
            className={styles.logoutButton}
            onClick={handleLogout}
            disabled={isLoggingOut}
          >
            {isLoggingOut ? t("loggingOut") : t("logout")}
          </button>
        </div>
      )}
    </main>
  )
}

export default ConnectionKey
