// components/parts/home/Top/Top.tsx
import React, { useCallback } from "react"
import { Link } from "react-router-dom"
import { openUrl } from "@tauri-apps/plugin-opener"
import styles from "./Top.module.scss"
import SettingsIcon from "../../../../icons/general/SettingsIcon"
import TelegramIcon from "../../../../icons/general/TelegramIcon"

const TELEGRAM_URL = "https://desktop.telegram.org/?setln=ru"

interface TopProps {
  disabled?: boolean
}

const Top: React.FC<TopProps> = ({ disabled = false }) => {
  const handleTelegramOpen = useCallback(() => {
    if (disabled) {
      console.log("🔒 [Top] Button is disabled, ignoring click")
      return
    }
    openUrl(TELEGRAM_URL)
  }, [disabled])

  return (
    <div className={`${styles.top} ${disabled ? styles.disabled : ""}`}>
      <div className={styles.settings}>
        <Link
          to={disabled ? "#" : "/settings"}
          onClick={e => {
            if (disabled) {
              e.preventDefault()
              console.log("🔒 [Top] Settings link is disabled, ignoring click")
            }
          }}
          aria-label="Open settings"
          className={disabled ? styles.disabledLink : ""}
        >
          <SettingsIcon />
        </Link>
      </div>

      <div className={styles.telegram}>
        <button
          onClick={handleTelegramOpen}
          className={styles.telegramButton}
          disabled={disabled}
          aria-label="Open Telegram"
        >
          <TelegramIcon />
        </button>
      </div>
    </div>
  )
}

export default Top
