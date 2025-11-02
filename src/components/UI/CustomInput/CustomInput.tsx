import React, { ChangeEvent } from "react"
import styles from "./CustomInput.module.scss"

interface CustomInputProps {
  type: string
  placeholder: string
  value: string
  onChange: (e: ChangeEvent<HTMLInputElement>) => void
  disabled: boolean
}

const CustomInput: React.FC<CustomInputProps> = ({
  type,
  placeholder,
  value,
  onChange,
  disabled,
}) => {
  return (
    <input
      className={disabled ? `${styles.input} ${styles.disabled}` : styles.input}
      type={type}
      placeholder={placeholder}
      value={value}
      onChange={onChange}
      disabled={disabled}
    />
  )
}

export default CustomInput
