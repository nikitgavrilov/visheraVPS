// C:\Projects\current\Vishera\src\components\parts\rule-settings\CustomRule\CustomRule.tsx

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

  const handleFormSubmit = useCallback((e: FormEvent) => {
    e.preventDefault()
  }, [])

  const handleTextAreaChange = useCallback(
    (field: keyof IRule) => (e: ChangeEvent<HTMLTextAreaElement>) => {
      // Разрешаем менять данные, только если активно (хотя disabled textarea и так не даст)
      if (isRuleConfigurationActive) {
        onDataChange({ ...data, [field]: e.target.value })
      }
    },
    [data, onDataChange, isRuleConfigurationActive]
  )

  const handleProcessToggle = useCallback(
    (id: string | number, isEnabled: boolean) => {
      if (isRuleConfigurationActive) {
        const updatedProcesses = processes.map(process =>
          process.id === id ? { ...process, isEnabled } : process
        )
        onProcessesChange(updatedProcesses)
      }
    },
    [processes, onProcessesChange, isRuleConfigurationActive]
  )

  // ИСКУССТВЕННАЯ ПОДМЕНА ДЛЯ ВИЗУАЛА:
  // Если неактивно, показываем пустые значения.
  // Реальный стейт в RuleSettings остается нетронутым.
  const displayData = isRuleConfigurationActive
    ? data
    : { processName: "", domainName: "", IPCidr: "", ruleSet: "" }

  const displayProcesses = isRuleConfigurationActive
    ? processes
    : processes.map(p => ({ ...p, isEnabled: false }))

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
          items={displayProcesses} // Передаем подмененный массив
          onToggle={handleProcessToggle}
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomTextArea
          placeholder="Process Name Custom (каждое значение с новой строки: SHIFT+ENTER)"
          value={displayData.processName} // Передаем подмененное значение
          onChange={handleTextAreaChange("processName")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomTextArea
          placeholder="Domain Name (каждое значение с новой строки: SHIFT+ENTER)"
          value={displayData.domainName}
          onChange={handleTextAreaChange("domainName")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
      <div className={styles.field}>
        <CustomTextArea
          placeholder="IP Cidr (каждое значение с новой строки: SHIFT+ENTER)"
          value={displayData.IPCidr}
          onChange={handleTextAreaChange("IPCidr")}
          disabled={!isRuleConfigurationActive}
        />
      </div>
    </form>
  )
}

export default CustomRule
