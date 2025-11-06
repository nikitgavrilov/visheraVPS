// SelectServer.tsx
import React, { useState } from "react"
import styles from "./SelectServer.module.scss"
import FlagUSA from "../../../../icons/flags/FlagUSA"
import Dropdown from "../../../UI/Dropdown/Dropdown"
import { IServer } from "../../../../types/IServer"
import FlagJapan from "../../../../icons/flags/FlagJapan"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../../../hooks/tauri/useAuth"
import FlagKorea from "../../../../icons/flags/flagKorea"
import FlagKazakhstan from "../../../../icons/flags/FlagKazakhstan"
import FlagHK from "../../../../icons/flags/FlagHK"
import FlagNetherlands from "../../../../icons/flags/FlagNetherlands"
import FlagSerbia from "../../../../icons/flags/FlagSerbia"
import FlagGermany from "../../../../icons/flags/FlagGermany"
import FlagFinland from "../../../../icons/flags/FlagFinland"

const FAKE_SERVERS: IServer[] = [
  { id: 1, icon: <FlagUSA />, title: "USA" },
  { id: 2, icon: <FlagJapan />, title: "Japan" },
  { id: 3, icon: <FlagKorea />, title: "Korea" },
  { id: 4, icon: <FlagKazakhstan />, title: "Kazakhstan" },
  { id: 5, icon: <FlagHK />, title: "Hong Kong" },
  { id: 6, icon: <FlagNetherlands />, title: "Netherlands" },
  { id: 7, icon: <FlagSerbia />, title: "Serbia" },
  { id: 8, icon: <FlagGermany />, title: "Germany" },
  { id: 9, icon: <FlagFinland />, title: "Finland" },
]

const SelectServer: React.FC = () => {
  const [selectedServer, setSelectedServer] = useState<IServer>(FAKE_SERVERS[0])
  const { t } = useTranslation()
  const { isAuthenticated } = useAuth()

  return (
    <div className={styles.selectServer}>
      <h2 className={styles.title}>{isAuthenticated ? t("selectServer") : t("authMessage")}</h2>
      <Dropdown
        title={selectedServer.title}
        icon={selectedServer.icon}
        content={FAKE_SERVERS}
        isIconLeft={true}
        selectedItem={selectedServer}
        onSelect={setSelectedServer}
        disabled={!isAuthenticated}
      />
    </div>
  )
}

export default SelectServer
