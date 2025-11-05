// InputKey.tsx:
import React, { ChangeEvent } from "react"
import CustomInput from "../../../UI/CustomInput/CustomInput"

interface InputKeyProps {
  value: string
  onChange: (item: string) => void
  error: string
}

const InputKey: React.FC<InputKeyProps> = ({ value, onChange, error }) => {
  const handleInputChange = (e: ChangeEvent<HTMLInputElement>) => {
    onChange(e.target.value)
  }

  return (
    <form>
      <CustomInput
        type="text"
        placeholder="Key"
        disabled={false}
        value={value}
        onChange={handleInputChange}
        error={error}
      />
    </form>
  )
}

export default InputKey
