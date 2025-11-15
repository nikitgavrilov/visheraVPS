// components/parts/settings/SettingsList/SettingsList.tsx
import React from "react"
import styles from "./SettingsList.module.scss"
import { useTranslation } from "react-i18next"
import { useAppDispatch, useAppSelector } from "../../../../store/hooks"
import { switchTheme } from "../../../../store/slices/themeSwitcher.slice"
import { useAuth } from "../../../../hooks/tauri/useAuth"
import { useLanguage } from "../../../../hooks/useLanguage"
import NavLikeDropdown from "../../../UI/NavLikeDropdown/NavLikeDropdown"
import Dropdown from "../../../UI/Dropdown/Dropdown"
import { ISelectableItem } from "../../../../types/ISelectableItem"
import { ILanguage } from "../../../../types/ILanguage"

// Импорты иконок
import Rules from "../../../../icons/general/Rules"
import Sun from "../../../../icons/themes/Sun"
import SunTheme from "../../../../icons/themes/SunTheme"
import DarkTheme from "../../../../icons/themes/DarkTheme"
import Language from "../../../../icons/language/Language"
import ConnectionKeyIcon from "../../../../icons/general/ConnectionKeyIcon"

const THEMES: ISelectableItem[] = [
  { id: "0", title: "Light", icon: <SunTheme /> },
  { id: "1", title: "Dark", icon: <DarkTheme /> },
]

const SettingsList: React.FC = () => {
  const { t } = useTranslation()
  const { isAuthenticated } = useAuth()
  const { selectedLanguage, languages, changeLanguage } = useLanguage()

  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)
  const dispatch = useAppDispatch()

  const handleThemeSelect = (theme: ISelectableItem) => {
    dispatch(switchTheme(theme.title === "Dark"))
  }

  const handleLanguageSelect = (language: ISelectableItem) => {
    changeLanguage(language as ILanguage)
  }

  const selectedTheme = isThemeDark ? THEMES[1] : THEMES[0]

  return (
    <div className={styles.list}>
      <NavLikeDropdown
        title={t("connectionKey")}
        icon={<ConnectionKeyIcon />}
        link="/connection-key"
      />

      <NavLikeDropdown
        title={t("routingSettings")}
        icon={<Rules />}
        link="/rules"
        disabled={!isAuthenticated}
      />

      <Dropdown
        isIconLeft={false}
        title={t("themes")}
        icon={<Sun />}
        content={THEMES}
        onSelect={handleThemeSelect}
        selectedItem={selectedTheme}
        absoluteContent={false} // Отключаем абсолютное позиционирование для Settings
      />

      <Dropdown
        isIconLeft={false}
        title={t("language")}
        icon={<Language />}
        content={languages}
        onSelect={handleLanguageSelect}
        selectedItem={selectedLanguage}
        absoluteContent={false} // Отключаем абсолютное позиционирование для Settings
      />
    </div>
  )
}

export default SettingsList
