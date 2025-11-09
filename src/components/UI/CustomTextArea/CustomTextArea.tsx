// components/UI/CustomTextArea/CustomTextArea.tsx
import React, { ChangeEvent, KeyboardEvent } from "react"
import styles from "./CustomTextArea.module.scss"

interface CustomTextAreaProps {
  placeholder: string
  value: string
  onChange: (e: ChangeEvent<HTMLTextAreaElement>) => void
  disabled: boolean
  error?: string
  rows?: number
}

const CustomTextArea: React.FC<CustomTextAreaProps> = ({
  placeholder,
  value,
  onChange,
  disabled,
  error,
  rows = 4,
}) => {
  const handleKeyDown = (e: KeyboardEvent<HTMLTextAreaElement>) => {
    // SHIFT + ENTER - добавляет новую строку
    if (e.key === "Enter" && e.shiftKey) {
      return // Позволяем стандартное поведение (добавление новой строки)
    }

    // ENTER без SHIFT - предотвращаем отправку формы
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault()
    }
  }

  return (
    <div className={styles.container}>
      <textarea
        className={`${styles.textarea} ${error ? styles.error : ""} ${
          disabled ? styles.disabled : ""
        }`}
        placeholder={placeholder}
        value={value}
        onChange={onChange}
        disabled={disabled}
        onKeyDown={handleKeyDown}
        rows={rows}
      />
      {error && <span className={styles.errorMessage}>{error}</span>}

      {/* Подсказка для пользователя */}
      <div className={styles.hint}>💡 Используйте SHIFT + ENTER для новой строки</div>
    </div>
  )
}

export default CustomTextArea
