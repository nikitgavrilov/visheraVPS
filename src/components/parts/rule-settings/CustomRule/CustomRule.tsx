import React, { ChangeEvent, FormEvent } from "react"
import styles from "./CustomRule.module.scss"
import ToggleSwitcher from "../../../UI/ToggleSwitcher/ToggleSwitcher"
import { IRule } from "../../../../types/IRule"
import CustomInput from "../../../UI/CustomInput/CustomInput"
import ToggleDropdown from "../../../UI/ToggleDropdown/ToggleDropdown"
import {
  DEFAULT_RULE_DATA,
  DEFAULT_PROCESSES,
  CUSTOM_RULE_STORAGE_KEYS,
} from "../../../../config/ruleSettings"
import useToggleItems from "../../../../hooks/useToggleItems"
import useLocalStorageState from "../../../../hooks/useLocalStorage"

const CustomRule: React.FC = () => {
  const [data, setData] = useLocalStorageState<IRule>(
    CUSTOM_RULE_STORAGE_KEYS.DATA,
    DEFAULT_RULE_DATA
  )

  const [isRuleConfigurationActive, setIsRuleConfigurationActive] = useLocalStorageState(
    CUSTOM_RULE_STORAGE_KEYS.ACTIVE,
    false
  )

  const [processes, handleToggle] = useToggleItems(
    DEFAULT_PROCESSES,
    CUSTOM_RULE_STORAGE_KEYS.PROCESSES
  )

  const handleFormSubmit = (e: FormEvent) => {
    e.preventDefault()
    console.log("Form data:", data)
    console.log(
      "Active processes:",
      processes.filter(p => p.isEnabled)
    )
    console.log("Rule configuration active:", isRuleConfigurationActive)
  }

  const handleInputChange = (field: keyof IRule) => (e: ChangeEvent<HTMLInputElement>) => {
    setData(prev => ({ ...prev, [field]: e.target.value }))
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
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Process Name Custom"
          value={data.processName}
          onChange={handleInputChange("processName")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Domain Name"
          value={data.domainName}
          onChange={handleInputChange("domainName")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Rule Set"
          value={data.ruleSet}
          onChange={handleInputChange("ruleSet")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="IP Cidr"
          value={data.IPCidr}
          onChange={handleInputChange("IPCidr")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
    </form>
  )
}

export default CustomRule
