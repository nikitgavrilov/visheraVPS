import React, { useCallback } from "react"
import { Link } from "react-router-dom"
import { openUrl } from "@tauri-apps/plugin-opener"
import styles from "./Top.module.scss"
import SettingsIcon from "../../../../icons/general/SettingsIcon"
import TelegramIcon from "../../../../icons/general/TelegramIcon"

const TELEGRAM_URL = "https://desktop.telegram.org/?setln=ru"

const Top: React.FC = () => {
  const handleTelegramOpen = useCallback(() => {
    openUrl(TELEGRAM_URL)
  }, [])

  return (
    <div className={styles.top}>
      <div className={styles.settings}>
        <Link
          to="/settings"
          aria-label="Open settings"
        >
          <SettingsIcon />
        </Link>
      </div>

      <div className={styles.telegram}>
        <button
          onClick={handleTelegramOpen}
          className={styles.telegramButton}
          aria-label="Open Telegram"
        >
          <TelegramIcon />
        </button>
      </div>
    </div>
  )
}

export default Top
