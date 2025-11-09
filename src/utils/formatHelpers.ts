// Функция для преобразования массива в строку с переносами
export const arrayToNewLineString = (array: string[]): string => {
  return array.filter(item => item.trim().length > 0).join("\n")
}

// Функция для преобразования строки с запятыми в строку с переносами (для миграции)
export const migrateCommaToNewLine = (commaString: string): string => {
  if (!commaString.trim()) return ""
  return commaString
    .split(",")
    .map(item => item.trim())
    .filter(item => item.length > 0)
    .join("\n")
}
