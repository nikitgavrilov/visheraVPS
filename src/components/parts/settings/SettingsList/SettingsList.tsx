// SettingsList.tsx
import React, { useState, useEffect } from "react"
import styles from "./SettingsList.module.scss"
import NavLikeDropdown from "../../../UI/NavLikeDropdown/NavLikeDropdown"
import Rules from "../../../../icons/general/Rules"
import Dropdown from "../../../UI/Dropdown/Dropdown"
import Sun from "../../../../icons/themes/Sun"
import { ITheme } from "../../../../types/ITheme"
import SunTheme from "../../../../icons/themes/SunTheme"
import DarkTheme from "../../../../icons/themes/DarkTheme"
import { ILanguage } from "../../../../types/ILanguage"
import FlagRussia from "../../../../icons/flags/FlagRussia"
import FlagUSA from "../../../../icons/flags/FlagUSA"
import Language from "../../../../icons/language/Language"
import { useAppDispatch, useAppSelector } from "../../../../store/hooks"
import { switchTheme } from "../../../../store/slices/themeSwitcher.slice"
import ConnectionKeyIcon from "../../../../icons/general/ConnectionKeyIcon"
import { useTranslation } from "react-i18next"
import useLocalStorageState from "../../../../hooks/useLocalStorage"
import { ISelectableItem } from "../../../../types/ISelectableItem"
import { useAuth } from "../../../../hooks/tauri/useAuth" // Импортируем хук авторизации

const THEMES: ITheme[] = [
  { id: 0, title: "Light", icon: <SunTheme /> },
  { id: 1, title: "Dark", icon: <DarkTheme /> },
]

const LANGUAGES: ILanguage[] = [
  { id: 0, title: "English", icon: <FlagUSA />, code: "en" },
  { id: 1, title: "Russian", icon: <FlagRussia />, code: "ru" },
]

const SettingsList: React.FC = () => {
  const { t, i18n } = useTranslation()
  const { isAuthenticated } = useAuth() // Получаем статус авторизации

  const [storedLanguage, setStoredLanguage] = useLocalStorageState<string>(
    "selectedLanguage",
    i18n.language
  )

  const [selectedLanguage, setSelectedLanguage] = useState<ILanguage>(
    LANGUAGES.find(lang => lang.code === i18n.language) || LANGUAGES[0]
  )

  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)
  const dispatch = useAppDispatch()

  useEffect(() => {
    if (storedLanguage && storedLanguage !== i18n.language) {
      i18n.changeLanguage(storedLanguage)
      setSelectedLanguage(LANGUAGES.find(lang => lang.code === storedLanguage) || LANGUAGES[0])
    }
  }, [storedLanguage, i18n])

  useEffect(() => {
    setSelectedLanguage(LANGUAGES.find(lang => lang.code === i18n.language) || LANGUAGES[0])
  }, [i18n.language])

  const handleThemeSelect = (theme: ITheme) => {
    dispatch(switchTheme(theme.title === "Dark"))
  }

  const handleLanguageSelect = (item: ISelectableItem) => {
    const language = item as ILanguage
    setSelectedLanguage(language)
    setStoredLanguage(language.code)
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
        title={t("ruleSettings")}
        icon={<Rules />}
        link="/rules"
        disabled={!isAuthenticated} // Отключаем если не авторизован
      />
      <Dropdown
        isIconLeft={false}
        title={t("themes")}
        icon={<Sun />}
        content={THEMES}
        onSelect={handleThemeSelect}
        selectedItem={selectedTheme}
      />
      <Dropdown
        isIconLeft={false}
        title={t("language")}
        icon={<Language />}
        content={LANGUAGES}
        onSelect={handleLanguageSelect}
        selectedItem={selectedLanguage}
      />
    </div>
  )
}

export default SettingsList
