import React, { ChangeEvent } from "react"
import CustomInput from "../../../UI/CustomInput/CustomInput"

interface InputKeyProps {
  value: string
  onChange: (item: string) => void
  error: string
  disabled?: boolean
  maxLength?: number
}

const InputKey: React.FC<InputKeyProps> = ({
  value,
  onChange,
  error,
  disabled = false,
  maxLength = 16,
}) => {
  const handleInputChange = (e: ChangeEvent<HTMLInputElement>) => {
    onChange(e.target.value)
  }

  return (
    <form>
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
