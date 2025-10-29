import React from "react"
import styles from "./ToggleDropdown.module.scss"
import ToggleDropdownHeader from "./ToggleDropdownHeader/ToggleDropdownHeader"

interface ToggleDropdownProps {}

const ToggleDropdown: React.FC<ToggleDropdownProps> = () => {
  return (
    <div className={styles.dropdown}>
      <ToggleDropdownHeader />
    </div>
  )
}

export default ToggleDropdown
