// CustomInput.tsx:
import React, { ChangeEvent } from "react"
import styles from "./CustomInput.module.scss"

interface CustomInputProps {
  type: string
  placeholder: string
  value: string
  onChange: (e: ChangeEvent<HTMLInputElement>) => void
  disabled: boolean
  error?: string
}

const CustomInput: React.FC<CustomInputProps> = ({
  type,
  placeholder,
  value,
  onChange,
  disabled,
  error,
}) => {
  return (
    <div className={styles.container}>
      <input
        className={`${styles.input} ${error ? styles.error : ""} ${
          disabled ? styles.disabled : ""
        }`}
        type={type}
        placeholder={placeholder}
        value={value}
        onChange={onChange}
        disabled={disabled}
      />
      {error && <span className={styles.errorMessage}>{error}</span>}
    </div>
  )
}

export default CustomInput
