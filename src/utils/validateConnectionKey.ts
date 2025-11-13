// utils/validationKey.ts
export interface ValidationResult {
  isValid: boolean
  error: string
}

export const validateConnectionKey = (
  key: string,
  t?: (key: string) => string
): ValidationResult => {
  // Если функция перевода не предоставлена, используем значения по умолчанию
  const defaultTranslations = {
    emptyString: "You trying to send an empty string",
    keyMustHave: "The key must contain exactly 16 characters",
    invalidChars: "The key must contain only digits and Latin letters (a-z, A-Z, 0-9)",
  }

  const getTranslation = (key: keyof typeof defaultTranslations): string => {
    if (t) {
      return t(`validateKey.${key}`)
    }
    return defaultTranslations[key]
  }

  if (!key.trim()) {
    return {
      isValid: false,
      error: getTranslation("emptyString"),
    }
  }

  // Проверка длины
  if (key.length !== 16) {
    return {
      isValid: false,
      error: getTranslation("keyMustHave"),
    }
  }

  // Проверка допустимых символов: цифры, прописные и строчные латинские буквы
  const keyRegex = /^[a-zA-Z0-9]{16}$/
  if (!keyRegex.test(key)) {
    return {
      isValid: false,
      error: getTranslation("invalidChars"),
    }
  }

  return { isValid: true, error: "" }
}

// Функция для форматирования ключа (например, добавление дефисов)
export const formatConnectionKey = (key: string): string => {
  return key.replace(/(.{4})/g, "$1-").slice(0, 19) // Формат: XXXX-XXXX-XXXX-XXXX
}
