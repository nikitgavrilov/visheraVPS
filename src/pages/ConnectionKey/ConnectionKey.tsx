// C:\Projects\current\Vishera\src\pages\ConnectionKey\ConnectionKey.tsx

import React from "react"
// Импорт useNavigate не обязателен, так как навигация теперь внутри хука useConnectionKey,
// но можно оставить, если используется где-то еще
import { useTranslation } from "react-i18next"
import styles from "./ConnectionKey.module.scss"
import Navigation from "../../components/UI/Navigation/Navigation"
import InputKey from "../../components/parts/connection-key/InputKey/InputKey"
import { useConnectionKey } from "../../hooks/useConnectionKey"

const ConnectionKey: React.FC = () => {
  const { t } = useTranslation()

  const {
    tempKey,
    error,
    isLoading,
    isLoggingOut,
    isAuthenticated,
    handleLogin,
    handleLogout,
    handleKeyChange,
  } = useConnectionKey()

  // Функция попытки входа
  const attemptLogin = () => {
    if (isLoading || isLoggingOut) return
    // Эта функция теперь сама валидирует, сохраняет и делает редирект на Home
    handleLogin()
  }

  // --- ИЗМЕНЕНИЕ ЗДЕСЬ ---
  // Раньше здесь был просто navigate("/settings")
  // Теперь мы вызываем ту же логику верификации
  const onDone = () => {
    attemptLogin()
  }

  return (
    <main className={styles.main}>
      <Navigation
        title={t("connectionKey")}
        onDone={onDone}
        // --- ВАЖНО ---
        // Блокируем кнопку "Готово" (спиннер вместо стрелочки), если идет загрузка
        disabled={isLoading || isLoggingOut}
      />
      <div className={styles.content}>
        <InputKey
          value={tempKey}
          onChange={handleKeyChange}
          error={error ? t(error) : ""}
          disabled={isLoading || isLoggingOut}
          onSubmit={attemptLogin} // Это обрабатывает нажатие Enter
        />

        {isAuthenticated && (
          <div className={styles.logoutSection}>
            <button
              className={styles.logoutButton}
              onClick={handleLogout}
              disabled={isLoggingOut || isLoading}
            >
              {isLoggingOut ? "..." : t("logout")}
            </button>
          </div>
        )}
      </div>
    </main>
  )
}

export default ConnectionKey
