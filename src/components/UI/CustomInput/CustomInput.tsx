import React, { ChangeEvent } from "react"
import styles from "./CustomInput.module.scss"

interface CustomInputProps {
  type: string
  isRuleConfigurationActive: boolean
  placeholder: string
  value: string
  onChange: (e: ChangeEvent<HTMLInputElement>) => void
}

const CustomInput: React.FC<CustomInputProps> = ({
  type,
  isRuleConfigurationActive,
  placeholder,
  value,
  onChange,
}) => {
  return (
    <input
      className={!isRuleConfigurationActive ? `${styles.input} ${styles.inactive}` : styles.input}
      type={type}
      disabled={!isRuleConfigurationActive}
      placeholder={placeholder}
      value={value}
      onChange={onChange}
    />
  )
}

export default CustomInput
