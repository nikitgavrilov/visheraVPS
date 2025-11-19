import React, { useCallback, useMemo } from "react"
import styles from "./PowerButton.module.scss"
import PowerIcon from "../../../../icons/general/PowerIcon"

interface PowerButtonProps {
  isConnected: boolean
  isConnecting: boolean
  onPowerToggle: () => void
  disabled?: boolean
  isReconnecting?: boolean
  subscriptionExpired?: boolean
}

type ButtonState = "off" | "connecting" | "on" | "reconnecting"

const PowerButton: React.FC<PowerButtonProps> = ({
  isConnected,
  isConnecting,
  onPowerToggle,
  disabled = false,
  isReconnecting = false,
  subscriptionExpired = false,
}) => {
  const buttonState = useMemo((): ButtonState => {
    if (isReconnecting) return "reconnecting"
    if (isConnecting) return "connecting"
    if (isConnected) return "on"
    return "off"
  }, [isConnected, isConnecting, isReconnecting])

  const handleClick = useCallback(() => {
    // Если кнопка заблокирована или подписка истекла - клик игнорируется
    if (disabled || subscriptionExpired) {
      console.log("🔒 [PowerButton] Button is disabled or subscription expired, ignoring click")
      return
    }
    onPowerToggle()
  }, [disabled, subscriptionExpired, onPowerToggle])

  const getButtonText = () => {
    if (isReconnecting) return "Reconnecting..."
    if (isConnecting) return "Connecting..."
    if (isConnected) return "Disconnect"
    return "Connect"
  }

  const getDisabledText = () => {
    if (subscriptionExpired) {
      return "Subscription expired"
    }
    return "Please wait..."
  }

  return (
    <div className={styles.powerButton}>
      <div
        className={`${styles.circle} ${styles[buttonState]} ${
          disabled || subscriptionExpired ? styles.disabled : ""
        } ${subscriptionExpired ? styles.subscriptionExpired : ""}`}
        onClick={handleClick}
      >
        <div className={styles.icon}>
          <PowerIcon />
        </div>
      </div>

      {(isConnecting || isReconnecting) && (
        <div className={styles.connectingText}>{getButtonText()}</div>
      )}

      {/* Показываем текст, только если не идет процесс подключения */}
      {(disabled || subscriptionExpired) && !isConnecting && !isReconnecting && (
        <div
          className={`${styles.disabledText} ${
            subscriptionExpired ? styles.subscriptionExpiredText : ""
          }`}
        >
          {getDisabledText()}
        </div>
      )}
    </div>
  )
}

export default PowerButton
