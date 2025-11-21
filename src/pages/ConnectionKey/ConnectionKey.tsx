// C:\Projects\current\Vishera\src\pages\ConnectionKey\ConnectionKey.tsx

import React from "react"
import { useNavigate } from "react-router-dom"
import { useTranslation } from "react-i18next"
import styles from "./ConnectionKey.module.scss"
import Navigation from "../../components/UI/Navigation/Navigation"
import InputKey from "../../components/parts/connection-key/InputKey/InputKey" // Убедитесь, что путь верен
import { useConnectionKey } from "../../hooks/useConnectionKey"

const ConnectionKey: React.FC = () => {
  const { t } = useTranslation()
  const navigate = useNavigate()

  const { tempKey, error, isLoading, isLoggingOut, handleLogin, handleKeyChange } =
    useConnectionKey()

  const onDone = () => {
    navigate("/settings")
  }

  // Обработчик для передачи в InputKey (сработает при нажатии Enter)
  const attemptLogin = async () => {
    if (isLoading) return

    // Ждем результата выполнения
    const success = await handleLogin()

    // Если логин успешен - редиректим
    if (success) {
      navigate("/")
    }
  }

  return (
    <main className={styles.main}>
      <Navigation
        title={t("connectionKey")}
        onDone={onDone}
      />
      {/* 
         Сохраняем оригинальную верстку: 
         убраны ButtonBorder и NextButton, которые я добавлял ранее.
         Оставлен только div с классом content и инпутом.
      */}
      <div className={styles.content}>
        <InputKey
          value={tempKey}
          onChange={handleKeyChange}
          error={error ? t(error) : ""}
          disabled={isLoading || isLoggingOut}
          // Передаем функцию для обработки нажатия Enter
          onSubmit={attemptLogin}
        />
      </div>
    </main>
  )
}

export default ConnectionKey
