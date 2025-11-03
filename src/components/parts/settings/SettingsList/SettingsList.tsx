import React, { useState } from "react"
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

const THEMES: ITheme[] = [
  { id: 0, title: "Light", icon: <SunTheme /> },
  { id: 1, title: "Dark", icon: <DarkTheme /> },
]

const LANGUAGES: ILanguage[] = [
  { id: 0, title: "English", icon: <FlagUSA /> },
  { id: 1, title: "Russian", icon: <FlagRussia /> },
]

const SettingsList: React.FC = () => {
  const [selectedLanguage, setSelectedLanguage] = useState<ILanguage>(LANGUAGES[0])

  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)
  const dispatch = useAppDispatch()

  const handleThemeSelect = (theme: ITheme) => {
    dispatch(switchTheme(theme.title === "Dark"))
  }
  const selectedTheme = isThemeDark ? THEMES[1] : THEMES[0]

  return (
    <div className={styles.list}>
      <NavLikeDropdown
        title="Connection Key"
        icon={<ConnectionKeyIcon />}
        link="/connection-key"
      />
      <NavLikeDropdown
        title="Rule Settings"
        icon={<Rules />}
        link="/rules"
      />
      <Dropdown
        isIconLeft={false}
        title="Themes"
        icon={<Sun />}
        content={THEMES}
        onSelect={handleThemeSelect}
        selectedItem={selectedTheme}
      />
      <Dropdown
        isIconLeft={false}
        title="Language"
        icon={<Language />}
        content={LANGUAGES}
        onSelect={setSelectedLanguage}
        selectedItem={selectedLanguage}
      />
    </div>
  )
}

export default SettingsList
