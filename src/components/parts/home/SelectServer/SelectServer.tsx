import React, { useState } from "react"
import styles from "./SelectServer.module.scss"
import FlagRussia from "../../../../icons/flags/FlagRussia"
import FlagUSA from "../../../../icons/flags/FlagUSA"
import Dropdown from "../../../UI/Dropdown/Dropdown"
import { IServer } from "../../../../types/IServer"
import FlagJapan from "../../../../icons/flags/FlagJapan"

const FAKE_SERVERS: IServer[] = [
  { id: 0, icon: <FlagRussia />, title: "Russia" },
  { id: 1, icon: <FlagUSA />, title: "USA" },
  { id: 2, icon: <FlagJapan />, title: "Japan" },
]

const SelectServer: React.FC = () => {
  const [selectedServer, setSelectedServer] = useState<IServer>(FAKE_SERVERS[0])

  return (
    <div className={styles.selectServer}>
      <h2 className={styles.title}>Select Server</h2>
      <Dropdown
        title={selectedServer.title}
        icon={selectedServer.icon}
        content={FAKE_SERVERS}
        contentType="server"
        selectedItem={selectedServer}
        onSelect={setSelectedServer}
      />
    </div>
  )
}

export default SelectServer
