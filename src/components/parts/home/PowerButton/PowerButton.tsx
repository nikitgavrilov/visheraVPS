// PowerButton.tsx
import React, { useState } from "react"
import styles from "./PowerButton.module.scss"
import PowerIcon from "../../../../icons/general/PowerIcon"
import { useAuth } from "../../../../hooks/tauri/useAuth" // Импортируем хук авторизации

const PowerButton: React.FC = () => {
  const [isOn, setIsOn] = useState(false)
  const { isAuthenticated } = useAuth() // Получаем статус авторизации

  const togglePower = () => {
    if (!isAuthenticated) return // Если не авторизован, ничего не делаем
    setIsOn(!isOn)
  }

  return (
    <div className={styles.powerButton}>
      <div
        className={`${styles.circle} ${isOn ? styles.on : ""} ${
          !isAuthenticated ? styles.disabled : ""
        }`}
        onClick={togglePower}
      >
        <div className={styles.icon}>
          <PowerIcon />
        </div>
      </div>
    </div>
  )
}

export default PowerButton
