import { useState, useEffect, useCallback } from "react"
import { useTranslation } from "react-i18next"
import { ILanguage } from "../types/ILanguage"
import { useLocalStorageState } from "./useLocalStorage"
import FlagUSA from "../icons/flags/FlagUSA"
import FlagRussia from "../icons/flags/FlagRussia"

const LANGUAGES: ILanguage[] = [
  { id: 0, title: "English", icon: <FlagUSA />, code: "en" },
  { id: 1, title: "Russian", icon: <FlagRussia />, code: "ru" },
]

interface UseLanguageReturn {
  selectedLanguage: ILanguage
  languages: ILanguage[]
  changeLanguage: (language: ILanguage) => void
}

export const useLanguage = (): UseLanguageReturn => {
  const { i18n } = useTranslation()
  const [storedLanguage, setStoredLanguage] = useLocalStorageState<string>(
    "selectedLanguage",
    i18n.language
  )

  const [selectedLanguage, setSelectedLanguage] = useState<ILanguage>(
    () => LANGUAGES.find(lang => lang.code === i18n.language) || LANGUAGES[0]
  )

  // Синхронизация с i18n и localStorage
  useEffect(() => {
    if (storedLanguage && storedLanguage !== i18n.language) {
      i18n.changeLanguage(storedLanguage)
    }
  }, [storedLanguage, i18n])

  // Обновление выбранного языка при изменении i18n
  useEffect(() => {
    const currentLanguage = LANGUAGES.find(lang => lang.code === i18n.language) || LANGUAGES[0]
    setSelectedLanguage(currentLanguage)
  }, [i18n.language])

  const changeLanguage = useCallback(
    (language: ILanguage) => {
      setSelectedLanguage(language)
      setStoredLanguage(language.code)
    },
    [setStoredLanguage]
  )

  return {
    selectedLanguage,
    languages: LANGUAGES,
    changeLanguage,
  }
}
