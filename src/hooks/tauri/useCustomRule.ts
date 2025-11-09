// hooks/tauri/useCustomRule.ts
import { useState, useCallback } from "react"
import { generateAdvancedRuleConfig } from "../../config/tauri.commands.config"
import {
  CUSTOM_RULE_STORAGE_KEYS,
  parseNewLineSeparated,
  DEFAULT_PROCESSES,
} from "../../config/rule.settings.config"
import { IRule } from "../../types/IRule"
import { IToggleItem } from "../../types/IToggleItem"

export const useCustomRule = () => {
  const [generating, setGenerating] = useState(false)
  const [error, setError] = useState<string | null>(null)

  // Функция для получения данных custom rule из localStorage
  const getCustomRuleData = useCallback(() => {
    try {
      const savedData = localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.DATA)
      const savedProcesses = localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.PROCESSES)
      const savedActive = localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.ACTIVE)

      if (!savedData || !savedProcesses || savedActive === null) {
        return null
      }

      const data: IRule = JSON.parse(savedData)
      const processesState: { id: string | number; isEnabled: boolean }[] =
        JSON.parse(savedProcesses)
      const isActive = savedActive === "true"

      return {
        isActive,
        data,
        processesState,
      }
    } catch (err) {
      console.error("Error loading custom rule data:", err)
      return null
    }
  }, [])

  // Функция для генерации custom rule конфигурации
  const generateCustomRuleConfig = async (): Promise<boolean> => {
    try {
      setGenerating(true)
      setError(null)

      const customRuleData = getCustomRuleData()

      if (!customRuleData) {
        throw new Error("No custom rule configuration found")
      }

      if (!customRuleData.isActive) {
        throw new Error("Custom rule configuration is not active")
      }

      console.log("🔄 Generating custom rule configuration...", customRuleData)

      // Получаем включенные процессы по их ID и извлекаем ruleName
      const enabledProcessNames = customRuleData.processesState
        .filter(p => p.isEnabled)
        .map(p => {
          const process = DEFAULT_PROCESSES.find(dp => dp.id === p.id)
          return process?.ruleName || ""
        })
        .filter(ruleName => ruleName.length > 0)

      // Парсим кастомные поля с использованием новой функции (новые строки вместо запятых)
      const customProcessNames = parseNewLineSeparated(customRuleData.data.processName)
      const domains = parseNewLineSeparated(customRuleData.data.domainName)
      const ipCidrs = parseNewLineSeparated(customRuleData.data.IPCidr)

      console.log("📦 Custom rule data:", {
        enabledProcessNames,
        customProcessNames,
        domains,
        ipCidrs,
      })

      // Отправляем данные в бекенд
      const result = await generateAdvancedRuleConfig(
        enabledProcessNames,
        customProcessNames,
        domains,
        ipCidrs
      )

      console.log("✅ Custom rule configuration generated successfully")
      return result
    } catch (err) {
      const errorMessage =
        err instanceof Error ? err.message : "Failed to generate custom rule configuration"
      console.error("❌ Custom rule generation error:", errorMessage)
      setError(errorMessage)
      throw err
    } finally {
      setGenerating(false)
    }
  }

  // Функция для проверки, активен ли custom режим
  const isCustomModeActive = useCallback((): boolean => {
    const customRuleData = getCustomRuleData()
    return customRuleData?.isActive || false
  }, [getCustomRuleData])

  return {
    generating,
    error,
    generateCustomRuleConfig,
    isCustomModeActive,
    getCustomRuleData,
    clearError: () => setError(null),
  }
}
