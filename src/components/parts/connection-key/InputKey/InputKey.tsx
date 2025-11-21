import React, { ChangeEvent, FormEvent } from "react"
import CustomInput from "../../../UI/CustomInput/CustomInput"

interface InputKeyProps {
  value: string
  onChange: (item: string) => void
  error: string
  disabled?: boolean
  maxLength?: number
  // Добавляем проп для обработки Enter
  onSubmit?: () => void
}

const InputKey: React.FC<InputKeyProps> = ({
  value,
  onChange,
  error,
  disabled = false,
  maxLength = 16,
  onSubmit,
}) => {
  const handleInputChange = (e: ChangeEvent<HTMLInputElement>) => {
    onChange(e.target.value)
  }

  const handleFormSubmit = (e: FormEvent) => {
    e.preventDefault() // <-- ГЛАВНОЕ: Останавливает "мигание" (перезагрузку)
    if (onSubmit) {
      onSubmit()
    }
  }

  return (
    <form onSubmit={handleFormSubmit}>
      <CustomInput
        type="text"
        placeholder={disabled ? "Authenticating..." : "Enter 16-character key"}
        disabled={disabled}
        value={value}
        onChange={handleInputChange}
        error={error}
        maxLength={maxLength}
      />
    </form>
  )
}

export default InputKey
