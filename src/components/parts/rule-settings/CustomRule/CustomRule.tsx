// CustomRule.tsx
import React, { ChangeEvent, FormEvent } from "react"
import styles from "./CustomRule.module.scss"
import ToggleSwitcher from "../../../UI/ToggleSwitcher/ToggleSwitcher"
import { IRule } from "../../../../types/IRule"
import CustomInput from "../../../UI/CustomInput/CustomInput"
import ToggleDropdown from "../../../UI/ToggleDropdown/ToggleDropdown"
import { IToggleItem } from "../../../../types/IToggleItem"
import { useTranslation } from "react-i18next"

interface CustomRuleProps {
  data: IRule
  onDataChange: (data: IRule) => void
  processes: IToggleItem[]
  onProcessesChange: (processes: IToggleItem[]) => void
  isRuleConfigurationActive: boolean
  onRuleConfigurationActiveChange: (isActive: boolean) => void
}

const CustomRule: React.FC<CustomRuleProps> = ({
  data,
  onDataChange,
  processes,
  onProcessesChange,
  isRuleConfigurationActive,
  onRuleConfigurationActiveChange,
}) => {
  const { t } = useTranslation()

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
    onDataChange({ ...data, [field]: e.target.value })
  }

  const handleProcessToggle = (id: string | number, isEnabled: boolean) => {
    const updatedProcesses = processes.map(process =>
      process.id === id ? { ...process, isEnabled } : process
    )
    onProcessesChange(updatedProcesses)
  }

  return (
    <form
      onSubmit={handleFormSubmit}
      className={styles.form}
    >
      <div className={styles.field}>
        <ToggleSwitcher
          title={t("ruleConfiguration")}
          placeholder="(custom)"
          isActive={isRuleConfigurationActive}
          onToggle={onRuleConfigurationActiveChange}
        />
      </div>
      <h2 className={styles.title}>{t("customRuleSet")}</h2>
      <div className={styles.field}>
        <ToggleDropdown
          title="Process Name"
          items={processes}
          onToggle={handleProcessToggle}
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
