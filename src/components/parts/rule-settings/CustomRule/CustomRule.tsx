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

const PROCESSES_TEMPLATE: Omit<IToggleItem, "isEnabled">[] = [
  { id: 0, icon: <TwitchIcon />, title: "Twitch" },
  { id: 1, icon: <SpotifyIcon />, title: "Spotify" },
  { id: 2, icon: <DiscordIcon />, title: "Discord" },
  { id: 3, icon: <YoutubeIcon />, title: "YouTube" },
  { id: 4, icon: <DiscordIcon />, title: "Discord" },
  { id: 5, icon: <YoutubeIcon />, title: "YouTube" },
]

const STORAGE_KEY = "custom-rule-processes"

const CustomRule: React.FC = () => {
  const [data, setData] = useState<IRule>(DEFAULT_DATA)

  const [processes, setProcesses] = useState<IToggleItem[]>(() => {
    const saved = localStorage.getItem(STORAGE_KEY)
    if (!saved) {
      return PROCESSES_TEMPLATE.map(item => ({ ...item, isEnabled: false }))
    }

    try {
      const savedStates: { id: string | number; isEnabled: boolean }[] = JSON.parse(saved)
      const savedMap = new Map(savedStates.map(s => [s.id, s.isEnabled]))

      return PROCESSES_TEMPLATE.map(item => ({
        ...item,
        isEnabled: savedMap.has(item.id) ? savedMap.get(item.id)! : false,
      }))
    } catch (e) {
      console.warn("Failed to parse saved processes, using defaults", e)
      return PROCESSES_TEMPLATE.map(item => ({ ...item, isEnabled: false }))
    }
  })

  const [isRuleConfigurationActive, setIsRuleConfigurationActive] = useState(false)

  const handleToggle = (id: string | number, isEnabled: boolean) => {
    setProcesses(prev => prev.map(item => (item.id === id ? { ...item, isEnabled } : item)))
  }

  useEffect(() => {
    const serializable = processes.map(({ id, isEnabled }) => ({ id, isEnabled }))
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(serializable))
    } catch (e) {
      console.warn("Failed to save processes to localStorage", e)
    }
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
          title="Rule Configuration"
          placeholder="(custom)"
          isRuleConfigurationActive={isRuleConfigurationActive}
          onToggle={setIsRuleConfigurationActive}
        />
      </div>
      <h2 className={styles.title}>Custom Rule Set</h2>
      <div className={styles.field}>
        <ToggleDropdown
          title="Process Name"
          items={processes}
          onToggle={handleToggle}
          isRuleConfigurationActive={isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          isRuleConfigurationActive={isRuleConfigurationActive}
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
          isRuleConfigurationActive={isRuleConfigurationActive}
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
          isRuleConfigurationActive={isRuleConfigurationActive}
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
          isRuleConfigurationActive={isRuleConfigurationActive}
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
