import React from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import CustomRule from "../../components/parts/rule-settings/CustomRule/CustomRule"
import { CUSTOM_RULE_STORAGE_KEYS } from "../../config/ruleSettings"

const RuleSettings: React.FC = () => {
  const handleDone = () => {
    try {
      const ruleData = JSON.parse(localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.DATA) || "{}")

      const processes = JSON.parse(localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.PROCESSES) || "[]")
      const activeProcesses = processes.filter((process: any) => process.isEnabled)

      const isRuleConfigurationActive =
        localStorage.getItem(CUSTOM_RULE_STORAGE_KEYS.ACTIVE) === "true"

      const allData = {
        ruleConfiguration: {
          isActive: isRuleConfigurationActive,
          activeProcesses: activeProcesses,
        },
        ruleData: ruleData,
        timestamp: new Date().toISOString(),
      }
      console.log("Collected Rule Settings Data:", allData)
    } catch (error) {
      console.error("Error collecting rule settings data:", error)
    }
  }

  return (
    <main>
      <Navigation
        title="Rule Settings"
        onDone={handleDone}
      />
      <CustomRule />
    </main>
  )
}

export default RuleSettings
