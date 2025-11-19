// C:\Projects\current\Vishera\src\components\parts\home\PowerButton\PowerButton.tsx

import React, { useMemo } from "react"
import styles from "./PowerButton.module.scss"
import PowerIcon from "../../../../icons/general/PowerIcon"

interface PowerButtonProps {
  isConnected: boolean
  isConnecting: boolean
  isReconnecting: boolean
  subscriptionExpired: boolean
  disabled?: boolean
  onPowerToggle: () => void
}

type ButtonState = "off" | "connecting" | "on" | "reconnecting"

const PowerButton: React.FC<PowerButtonProps> = ({
  isConnected,
  isConnecting,
  isReconnecting,
  subscriptionExpired,
  disabled = false,
  onPowerToggle,
}) => {
  const buttonState = useMemo((): ButtonState => {
    if (isReconnecting) return "reconnecting"
    if (isConnecting) return "connecting"
    if (isConnected) return "on"
    return "off"
  }, [isConnected, isConnecting, isReconnecting])

  const isInteractionDisabled = disabled || subscriptionExpired

  const handleClick = () => {
    if (isInteractionDisabled) return
    onPowerToggle()
  }

  const getText = () => {
    if (isReconnecting) return "Reconnecting..."
    if (isConnecting) return "Connecting..."
    if (isInteractionDisabled && subscriptionExpired) return "Subscription expired"
    if (isInteractionDisabled) return "Please wait..."
    return null // Текст Connect/Disconnect не отображается в дизайне, судя по коду
  }

  // Текст внутри кнопки или под ней? В оригинале под ней.
  // Текст "Connect/Disconnect" не рендерился в оригинале, только статусы.

  return (
    <div className={styles.powerButton}>
      <div
        className={`
          ${styles.circle} 
          ${styles[buttonState]} 
          ${isInteractionDisabled ? styles.disabled : ""} 
          ${subscriptionExpired ? styles.subscriptionExpired : ""}
        `}
        onClick={handleClick}
        role="button"
        tabIndex={isInteractionDisabled ? -1 : 0}
      >
        <div className={styles.icon}>
          <PowerIcon />
        </div>
      </div>

      {/* Отображение статусного текста */}
      {isConnecting || isReconnecting ? (
        <div className={styles.connectingText}>{getText()}</div>
      ) : isInteractionDisabled ? (
        <div
          className={`${styles.disabledText} ${
            subscriptionExpired ? styles.subscriptionExpiredText : ""
          }`}
        >
          {getText()}
        </div>
      ) : null}
    </div>
  )
}

export default PowerButton
