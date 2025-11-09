// PowerButton.tsx
import React from "react"
import styles from "./PowerButton.module.scss"
import PowerIcon from "../../../../icons/general/PowerIcon"
import { useAuth } from "../../../../hooks/tauri/useAuth"

interface PowerButtonProps {
  isConnected: boolean
  isConnecting: boolean
  onPowerToggle: () => void
  disabled?: boolean
}

const PowerButton: React.FC<PowerButtonProps> = ({
  isConnected,
  isConnecting,
  onPowerToggle,
  disabled = false,
}) => {
  const { isAuthenticated } = useAuth()

  const handleClick = () => {
    if (!isAuthenticated || disabled) return
    onPowerToggle()
  }

  // Определяем состояние кнопки
  let buttonState = "off"
  if (isConnecting) buttonState = "connecting"
  else if (isConnected) buttonState = "on"

  return (
    <div className={styles.powerButton}>
      <div
        className={`${styles.circle} ${styles[buttonState]} ${
          !isAuthenticated || disabled ? styles.disabled : ""
        }`}
        onClick={handleClick}
      >
        <div className={styles.icon}>
          <PowerIcon />
        </div>
      </div>

      {/* Индикатор состояния */}
      {isConnecting && (
        <div className={styles.connectingText}>
          {isConnecting ? "Connecting..." : "Generating Rules..."}
        </div>
      )}
    </div>
  )
}

export default PowerButton
