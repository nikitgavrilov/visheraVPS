import React from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import SettingsList from "../../components/parts/settings/SettingsList/SettingsList"
import { useTranslation } from "react-i18next"
import { useNavigate } from "react-router-dom"

const Settings: React.FC = () => {
  const navigate = useNavigate()
  const { t } = useTranslation()

  const handleDone = () => {
    navigate("/")
  }

  return (
    <main>
      <Navigation
        title={t("settings")}
        onDone={handleDone}
      />
      <SettingsList />
    </main>
  )
}

export default Settings
