import React, { useCallback, useMemo } from "react"
import styles from "./PowerButton.module.scss"
import PowerIcon from "../../../../icons/general/PowerIcon"

interface PowerButtonProps {
  isConnected: boolean
  isConnecting: boolean
  onPowerToggle: () => void
  disabled?: boolean
  isReconnecting?: boolean
}

type ButtonState = "off" | "connecting" | "on" | "reconnecting"

const PowerButton: React.FC<PowerButtonProps> = ({
  isConnected,
  isConnecting,
  onPowerToggle,
  disabled = false,
  isReconnecting = false,
}) => {
  const buttonState = useMemo((): ButtonState => {
    if (isReconnecting) return "reconnecting"
    if (isConnecting) return "connecting"
    if (isConnected) return "on"
    return "off"
  }, [isConnected, isConnecting, isReconnecting])

  const handleClick = useCallback(() => {
    if (disabled) {
      console.log("🔒 [PowerButton] Button is disabled, ignoring click")
      return
    }
    console.log("🔄 [PowerButton] Handling power toggle")
    onPowerToggle()
  }, [disabled, onPowerToggle])

  const getButtonText = () => {
    if (isReconnecting) return "Reconnecting..."
    if (isConnecting) return "Connecting..."
    if (isConnected) return "Disconnect"
    return "Connect"
  }

  return (
    <div className={styles.powerButton}>
      <div
        className={`${styles.circle} ${styles[buttonState]} ${disabled ? styles.disabled : ""}`}
        onClick={handleClick}
      >
        <div className={styles.icon}>
          <PowerIcon />
        </div>
      </div>

      {(isConnecting || isReconnecting) && (
        <div className={styles.connectingText}>{getButtonText()}</div>
      )}

      {disabled && !isConnecting && !isReconnecting && (
        <div className={styles.disabledText}>Please wait...</div>
      )}
    </div>
  )
}

export default PowerButton
