import React, { useCallback, useMemo } from "react"
import styles from "./PowerButton.module.scss"
import PowerIcon from "../../../../icons/general/PowerIcon"

interface PowerButtonProps {
  isConnected: boolean
  isConnecting: boolean
  onPowerToggle: () => void
  disabled?: boolean
}

type ButtonState = "off" | "connecting" | "on"

const PowerButton: React.FC<PowerButtonProps> = ({
  isConnected,
  isConnecting,
  onPowerToggle,
  disabled = false,
}) => {
  const buttonState = useMemo((): ButtonState => {
    if (isConnecting) return "connecting"
    if (isConnected) return "on"
    return "off"
  }, [isConnected, isConnecting])

  const handleClick = useCallback(() => {
    if (disabled) return
    onPowerToggle()
  }, [disabled, onPowerToggle])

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

      {isConnecting && <div className={styles.connectingText}>Connecting...</div>}
    </div>
  )
}

export default PowerButton
