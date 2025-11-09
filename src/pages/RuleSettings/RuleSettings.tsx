// pages/rule-settings/RuleSettings.tsx
import React, { useState, useEffect } from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import CustomRule from "../../components/parts/rule-settings/CustomRule/CustomRule"
import {
  CUSTOM_RULE_STORAGE_KEYS,
  DEFAULT_RULE_DATA,
  DEFAULT_PROCESSES,
} from "../../config/rule.settings.config"
import { IRule } from "../../types/IRule"
import { IToggleItem } from "../../types/IToggleItem"
import { useNavigate } from "react-router-dom"
import { useTranslation } from "react-i18next"
import { migrateCommaToNewLine } from "../../utils/formatHelpers"

const RuleSettings: React.FC = () => {
  const [tempData, setTempData] = useState<IRule>(DEFAULT_RULE_DATA)
  const [tempProcesses, setTempProcesses] = useState<IToggleItem[]>([])
  const [tempIsRuleConfigurationActive, setTempIsRuleConfigurationActive] = useState(false)
  const navigate = useNavigate()
  const { t } = useTranslation()

  useEffect(() => {
    try {
      const savedData = localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.DATA)
      if (savedData) {
        const parsedData = JSON.parse(savedData)

        // Мигрируем старые данные с запятыми на новые строки
        const migratedData = {
          ...parsedData,
          processName: migrateCommaToNewLine(parsedData.processName || ""),
          domainName: migrateCommaToNewLine(parsedData.domainName || ""),
          IPCidr: migrateCommaToNewLine(parsedData.IPCidr || ""),
        }

        setTempData(migratedData)
      }

      const savedProcesses = localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.PROCESSES)
      if (savedProcesses) {
        const processesState: { id: string | number; isEnabled: boolean }[] =
          JSON.parse(savedProcesses)
        const savedMap = new Map(processesState.map(p => [p.id, p.isEnabled]))

        // Создаем процессы с состоянием и ruleName
        const processesWithState = DEFAULT_PROCESSES.map(item => ({
          ...item,
          isEnabled: savedMap.has(item.id) ? savedMap.get(item.id)! : false,
        }))
        setTempProcesses(processesWithState)
      } else {
        // Инициализируем процессы с ruleName
        setTempProcesses(
          DEFAULT_PROCESSES.map(item => ({
            ...item,
            isEnabled: false,
          }))
        )
      }
      const savedActive = localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.ACTIVE)
      setTempIsRuleConfigurationActive(savedActive === "true")
    } catch (error) {
      console.error("Error loading initial data:", error)
    }
  }, [])

  const handleDone = () => {
    try {
      localStorage.setItem(CUSTOM_RULE_STORAGE_KEYS.DATA, JSON.stringify(tempData))
      localStorage.setItem(
        CUSTOM_RULE_STORAGE_KEYS.ACTIVE,
        JSON.stringify(tempIsRuleConfigurationActive)
      )
      const processesToSave = tempProcesses.map(({ id, isEnabled }) => ({ id, isEnabled }))
      localStorage.setItem(CUSTOM_RULE_STORAGE_KEYS.PROCESSES, JSON.stringify(processesToSave))

      const activeProcesses = tempProcesses.filter(process => process.isEnabled)

      const allData = {
        ruleConfiguration: {
          isActive: tempIsRuleConfigurationActive,
          activeProcesses: activeProcesses.map(p => ({
            id: p.id,
            title: p.title,
            ruleName: p.ruleName,
          })),
        },
        ruleData: tempData,
        timestamp: new Date().toISOString(),
      }
      console.log("Collected Rule Settings Data:", allData)
      navigate("/")
    } catch (error) {
      console.error("Error saving rule settings data:", error)
    }
  }

  return (
    <main>
      <Navigation
        title={t("ruleSettings")}
        onDone={handleDone}
      />
      <CustomRule
        data={tempData}
        onDataChange={setTempData}
        processes={tempProcesses}
        onProcessesChange={setTempProcesses}
        isRuleConfigurationActive={tempIsRuleConfigurationActive}
        onRuleConfigurationActiveChange={setTempIsRuleConfigurationActive}
      />
    </main>
  )
}

export default RuleSettings
