// i18n.config.ts
import i18n from "i18next"
import { initReactI18next } from "react-i18next"

const getStoredLanguage = (): string => {
  try {
    const stored = localStorage.getItem("selectedLanguage")
    return stored ? JSON.parse(stored) : "en"
  } catch (error) {
    return "en"
  }
}

const storedLanguage = getStoredLanguage()

i18n.use(initReactI18next).init({
  resources: {
    en: {
      translation: {
        // info block
        subscription: "Subscription",
        subscriptionDate: "Subscription Date",
        subscriptionDaysLeft: "Days Left",
        // info block
        // regimes block
        regimeCustom: "Custom",
        regimeGlobal: "Global",
        // regimes block
        // select server block
        selectServer: "Select Server",
        authMessage: "Authenticate to select server",
        // select server block
        // settings block
        connectionKey: "Connection Key",
        routingSettings: "Routing Settings",
        themes: "Themes",
        language: "Language",
        // settings block
        // navigation block
        back: "Back",
        settings: "Settings",
        // navigation block
        // rule settings block
        routingConfiguration: "Routing Configuration",
        customRuleSet: "Custom Rule Set",
        // rule settings block
        // logout block
        logout: "Logout",
        // logout block
        // validate key
        validateKey: {
          emptyString: "You trying to send an empty string",
          keyMustHave: "The key must contain exactly 16 characters",
          invalidChars: "The key must contain only digits and Latin letters (a-z, A-Z, 0-9)",
        },
        // validate key
        // lock screen key
        enterKey: "Please enter your key:",
        skip: "skip this...",
        sendKey: "Send Key",
        // lock screen key
        // system
        adminPrivilegesRequired: "Administrator privileges required! Please restart the app.",
        // updates
        newVersionAvailable: "New version available",
        updateNow: "Update Now",
        later: "Later",
        downloadingUpdate: "Downloading update...",
        updateFailed: "Update failed. Check logs.",
        pleaseWait: "Please wait",
      },
    },
    ru: {
      translation: {
        // info block
        subscription: "Подписка",
        subscriptionDate: "Дата подписки",
        subscriptionDaysLeft: "Конец подписки",
        // info block
        // regimes block
        regimeCustom: "Ручной",
        regimeGlobal: "Глобальный",
        // regimes block
        // select server block
        selectServer: "Выбрать сервер",
        authMessage: "Авторизуйтесь для выбора сервера",
        // select server block
        // settings block
        connectionKey: "Ключ подключения",
        routingSettings: "Маршрутизация",
        themes: "Темы",
        language: "Язык",
        // settings block
        // navigation block
        back: "Назад",
        settings: "Настройки",
        // navigation block
        // rule settings block
        routingConfiguration: "Маршрутизация",
        customRuleSet: "Установить пользовательские правила",
        // rule settings block
        // logout block
        logout: "Отключиться",
        // logout block
        // validate key
        validateKey: {
          emptyString: "Вы пытаетесь отправить пустую строку",
          keyMustHave: "Ключ должен содержать ровно 16 символов",
          invalidChars: "Ключ должен содержать только цифры и латинские буквы (a-z, A-Z, 0-9)",
        },
        // validate key
        // lock screen key
        enterKey: "Введите ваш ключ:",
        skip: "Пропустить...",
        sendKey: "Отправить ключ",
        // lock screen key
        // system
        adminPrivilegesRequired: "Требуются права администратора! Перезапустите приложение.",
        // updates
        newVersionAvailable: "Доступна новая версия",
        updateNow: "Обновить",
        later: "Позже",
        downloadingUpdate: "Загрузка обновления...",
        updateFailed: "Ошибка обновления. Проверьте логи.",
        pleaseWait: "Пожалуйста, подождите",
      },
    },
  },
  lng: storedLanguage,
  fallbackLng: "en",
  interpolation: {
    escapeValue: false,
  },
})

export default i18n
