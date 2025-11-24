// C:\Projects\current\Vishera\src\pages\RuleSettings\RuleSettings.tsx

import React, { useState, useEffect, useCallback } from "react"
import { useNavigate } from "react-router-dom"
import { useTranslation } from "react-i18next"
// --- ИМПОРТ СТИЛЕЙ ---
import styles from "./RuleSettings.module.scss"
// ---------------------
import Navigation from "../../components/UI/Navigation/Navigation"
import CustomRule from "../../components/parts/rule-settings/CustomRule/CustomRule"
import {
  CUSTOM_RULE_STORAGE_KEYS,
  DEFAULT_RULE_DATA,
  DEFAULT_PROCESSES,
} from "../../config/rule.settings.config"
import { IRule } from "../../types/IRule"
import { IToggleItem } from "../../types/IToggleItem"
import { migrateCommaToNewLine } from "../../utils/formatHelpers"
import { useAppDispatch } from "../../store/hooks"
import { setCustomRuleUpdated } from "../../store/slices/customRule.slice"
import { useSubscriptionInfo } from "../../hooks/tauri/useSubscriptionInfo"

const RuleSettings: React.FC = () => {
  const [tempData, setTempData] = useState<IRule>(DEFAULT_RULE_DATA)
  const [tempProcesses, setTempProcesses] = useState<IToggleItem[]>([])
  const [tempIsRuleConfigurationActive, setTempIsRuleConfigurationActive] = useState(false)

  const navigate = useNavigate()
  const { t } = useTranslation()
  const dispatch = useAppDispatch()

  const { isExpired, loading: subLoading } = useSubscriptionInfo()

  useEffect(() => {
    if (!subLoading && isExpired) {
      navigate("/")
    }
  }, [isExpired, subLoading, navigate])

  useEffect(() => {
    const loadSavedData = () => {
      try {
        const savedData = localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.DATA)
        if (savedData) {
          const parsedData = JSON.parse(savedData)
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

          const processesWithState = DEFAULT_PROCESSES.map(item => ({
            ...item,
            isEnabled: savedMap.has(item.id) ? savedMap.get(item.id)! : false,
          }))
          setTempProcesses(processesWithState)
        } else {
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
    }

    loadSavedData()
  }, [])

  const handleDone = useCallback(() => {
    try {
      localStorage.setItem(CUSTOM_RULE_STORAGE_KEYS.DATA, JSON.stringify(tempData))
      localStorage.setItem(
        CUSTOM_RULE_STORAGE_KEYS.ACTIVE,
        JSON.stringify(tempIsRuleConfigurationActive)
      )

      const processesToSave = tempProcesses.map(({ id, isEnabled }) => ({ id, isEnabled }))
      localStorage.setItem(CUSTOM_RULE_STORAGE_KEYS.PROCESSES, JSON.stringify(processesToSave))

      dispatch(setCustomRuleUpdated(Date.now()))

      navigate("/")
    } catch (error) {
      console.error("Error saving rule settings data:", error)
    }
  }, [tempData, tempProcesses, tempIsRuleConfigurationActive, navigate, dispatch])

  if (subLoading) return null

  return (
    // Применяем класс main
    <main className={styles.main}>
      {/* Навигация остается сверху, фиксированной высоты (в потоке flex) */}
      <Navigation
        title={t("routingSettings")}
        onDone={handleDone}
      />

      {/* Контейнер с прокруткой занимает всё оставшееся место */}
      <div className={styles.scrollContainer}>
        <CustomRule
          data={tempData}
          onDataChange={setTempData}
          processes={tempProcesses}
          onProcessesChange={setTempProcesses}
          isRuleConfigurationActive={tempIsRuleConfigurationActive}
          onRuleConfigurationActiveChange={setTempIsRuleConfigurationActive}
        />
      </div>
    </main>
  )
}

export default RuleSettings
