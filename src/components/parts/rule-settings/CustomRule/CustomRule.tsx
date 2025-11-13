import React, { ChangeEvent, FormEvent, useCallback } from "react"
import styles from "./CustomRule.module.scss"
import ToggleSwitcher from "../../../UI/ToggleSwitcher/ToggleSwitcher"
import { IRule } from "../../../../types/IRule"
import ToggleDropdown from "../../../UI/ToggleDropdown/ToggleDropdown"
import { IToggleItem } from "../../../../types/IToggleItem"
import { useTranslation } from "react-i18next"
import CustomTextArea from "../../../UI/CustomTextArea/CustomTextArea"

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

  const handleFormSubmit = useCallback(
    (e: FormEvent) => {
      e.preventDefault()
      console.log("Form data:", data)
      console.log(
        "Active processes:",
        processes.filter(p => p.isEnabled)
      )
      console.log("Rule configuration active:", isRuleConfigurationActive)
    },
    [data, processes, isRuleConfigurationActive]
  )

  const handleTextAreaChange = useCallback(
    (field: keyof IRule) => (e: ChangeEvent<HTMLTextAreaElement>) => {
      onDataChange({ ...data, [field]: e.target.value })
    },
    [data, onDataChange]
  )

  const handleProcessToggle = useCallback(
    (id: string | number, isEnabled: boolean) => {
      const updatedProcesses = processes.map(process =>
        process.id === id ? { ...process, isEnabled } : process
      )
      onProcessesChange(updatedProcesses)
    },
    [processes, onProcessesChange]
  )

  return (
    <form
      onSubmit={handleFormSubmit}
      className={styles.form}
    >
      <div className={styles.field}>
        <ToggleSwitcher
          title={t("routingConfiguration")}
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
        <CustomTextArea
          placeholder="Process Name Custom (каждое значение с новой строки: SHIFT+ENTER)"
          value={data.processName}
          onChange={handleTextAreaChange("processName")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomTextArea
          placeholder="Domain Name (каждое значение с новой строки: SHIFT+ENTER)"
          value={data.domainName}
          onChange={handleTextAreaChange("domainName")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomTextArea
          placeholder="IP Cidr (каждое значение с новой строки: SHIFT+ENTER)"
          value={data.IPCidr}
          onChange={handleTextAreaChange("IPCidr")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
    </form>
  )
}

export default CustomRule
