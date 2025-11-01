import React, { ChangeEvent, FormEvent, useEffect, useState } from "react"
import styles from "./CustomRule.module.scss"
import ToggleSwitcher from "../../../UI/ToggleSwitcher/ToggleSwitcher"
import { IRule } from "../../../../types/IRule"
import CustomInput from "../../../UI/CustomInput/CustomInput"
import ToggleDropdown from "../../../UI/ToggleDropdown/ToggleDropdown"
import { IToggleItem } from "../../../../types/IToggleItem"
import TwitchIcon from "../../../../icons/general/TwitchIcon"
import SpotifyIcon from "../../../../icons/general/SpotifyIcon"
import DiscordIcon from "../../../../icons/general/DiscordIcon"
import YoutubeIcon from "../../../../icons/general/YoutubeIcon"

const DEFAULT_DATA: IRule = {
  domainName: "",
  processName: "",
  ruleSet: "",
  IPCidr: "",
}

const DEFAULT_PROCESSES: IToggleItem[] = [
  {
    id: 0,
    icon: <TwitchIcon />,
    isEnabled: false,
    title: "Twitch",
  },
  {
    id: 1,
    icon: <SpotifyIcon />,
    isEnabled: false,
    title: "Spotify",
  },
  {
    id: 2,
    icon: <DiscordIcon />,
    isEnabled: false,
    title: "Discord",
  },
  {
    id: 3,
    icon: <YoutubeIcon />,
    isEnabled: false,
    title: "YouTube",
  },
]

const CustomRule: React.FC = () => {
  const [data, setData] = useState<IRule>(DEFAULT_DATA)
  const [processes, setProcesses] = useState<IToggleItem[]>(DEFAULT_PROCESSES)
  const [isRuleConfigurationActive, setIsRuleConfigurationActive] = useState(false)

  const handleToggle = (id: string | number, isEnabled: boolean) => {
    setProcesses(prev => prev.map(item => (item.id === id ? { ...item, isEnabled } : item)))
  }

  useEffect(() => {
    console.log(processes)
  }, [processes])

  const handleFormSubmit = (e: FormEvent) => {
    e.preventDefault()
    console.log(data)
  }

  return (
    <form
      onSubmit={handleFormSubmit}
      className={styles.form}
    >
      <div className={styles.field}>
        <ToggleSwitcher
          title="Ru-region"
          placeholder="(auto rule set)"
          isActive={isRuleConfigurationActive}
          onToggle={setIsRuleConfigurationActive}
        />
      </div>
      <h2 className={styles.title}>Custom Rule Set</h2>
      <div className={styles.field}>
        <ToggleDropdown
          title="Process Name"
          items={processes}
          onToggle={handleToggle}
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Process Name Custom"
          value={data.processName}
          onChange={(e: ChangeEvent<HTMLInputElement>) =>
            setData({ ...data, processName: e.target.value })
          }
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Domain Name"
          value={data.domainName}
          onChange={(e: ChangeEvent<HTMLInputElement>) =>
            setData({ ...data, domainName: e.target.value })
          }
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Rule Set"
          value={data.ruleSet}
          onChange={(e: ChangeEvent<HTMLInputElement>) =>
            setData({ ...data, ruleSet: e.target.value })
          }
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="IP Cidr"
          value={data.IPCidr}
          onChange={(e: ChangeEvent<HTMLInputElement>) =>
            setData({ ...data, IPCidr: e.target.value })
          }
        />
      </div>
    </form>
  )
}

export default CustomRule
