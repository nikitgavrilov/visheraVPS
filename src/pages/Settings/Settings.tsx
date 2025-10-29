import React from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import SettingsList from "../../components/parts/settings/SettingsList/SettingsList"

const Settings: React.FC = () => {
  return (
    <main>
      <Navigation title="Settings" />
      <SettingsList />
    </main>
  )
}

export default Settings
