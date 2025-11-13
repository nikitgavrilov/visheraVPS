import React, { ChangeEvent } from "react"
import styles from "./CustomInput.module.scss"

interface CustomInputProps {
  type: string
  placeholder: string
  value: string
  onChange: (e: ChangeEvent<HTMLInputElement>) => void
  disabled: boolean
  error?: string
  maxLength?: number
}

const CustomInput: React.FC<CustomInputProps> = ({
  type,
  placeholder,
  value,
  onChange,
  disabled,
  error,
  maxLength,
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
        aria-invalid={!!error}
        maxLength={maxLength}
        pattern="[a-zA-Z0-9]*"
        title="Only letters and numbers are allowed"
      />
      {error && (
        <span
          className={styles.errorMessage}
          role="alert"
        >
          {error}
        </span>
      )}
    </div>
  )
}

export default CustomInput
