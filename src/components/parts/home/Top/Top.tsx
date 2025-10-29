import React from "react"
import styles from "./Top.module.scss"
import { Link } from "react-router-dom"
import { openUrl } from "@tauri-apps/plugin-opener"
import SettingsIcon from "../../../../icons/general/SettingsIcon"
import TelegramIcon from "../../../../icons/general/TelegramIcon"

const Top: React.FC = () => {
  const openTelegram = () => {
    openUrl("https://desktop.telegram.org/?setln=ru")
  }

  return (
    <div className={styles.top}>
      <div className={styles.settings}>
        <Link to="/settings">
          <SettingsIcon />
        </Link>
      </div>
      <div className={styles.telegram}>
        <div onClick={openTelegram}>
          <TelegramIcon />
        </div>
      </div>
    </div>
  )
}

export default Top
