// SelectServer.tsx
import React, { useState } from "react"
import styles from "./SelectServer.module.scss"
import FlagRussia from "../../../../icons/flags/FlagRussia"
import FlagUSA from "../../../../icons/flags/FlagUSA"
import Dropdown from "../../../UI/Dropdown/Dropdown"
import { IServer } from "../../../../types/IServer"
import FlagJapan from "../../../../icons/flags/FlagJapan"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../../../hooks/tauri/useAuth"

const FAKE_SERVERS: IServer[] = [
  { id: 0, icon: <FlagRussia />, title: "Russia" },
  { id: 1, icon: <FlagUSA />, title: "USA" },
  { id: 2, icon: <FlagJapan />, title: "Japan" },
]

const SelectServer: React.FC = () => {
  const [selectedServer, setSelectedServer] = useState<IServer>(FAKE_SERVERS[0])
  const { t } = useTranslation()
  const { isAuthenticated } = useAuth() // Получаем статус авторизации

  return (
    <div className={styles.selectServer}>
      <h2 className={styles.title}>{t("selectServer")}</h2>
      <Dropdown
        title={selectedServer.title}
        icon={selectedServer.icon}
        content={FAKE_SERVERS}
        isIconLeft={true}
        selectedItem={selectedServer}
        onSelect={setSelectedServer}
        disabled={!isAuthenticated} // Отключаем если не авторизован
      />
      {!isAuthenticated && <div className={styles.authMessage}>{t("authMessage")}</div>}
    </div>
  )
}

export default SelectServer
