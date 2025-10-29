import React from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import CustomRule from "../../components/parts/rule-settings/CustomRule/CustomRule"

const RuleSettings: React.FC = () => {
  return (
    <main>
      <Navigation title="Rule Settings" />
      <CustomRule />
    </main>
  )
}

export default RuleSettings
