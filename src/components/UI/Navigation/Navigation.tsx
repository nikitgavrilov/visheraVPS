import React from "react"
import styles from "./Navigation.module.scss"
import Arrow from "../../../icons/arrows/Arrow"
import DoneArrow from "../../../icons/arrows/DoneArrow"
import { useNavigate } from "react-router-dom"

interface NavigationProps {
  title: string
  onDone: () => void
}

const Navigation: React.FC<NavigationProps> = ({ title, onDone }) => {
  const navigate = useNavigate()
  const goBack = () => {
    navigate(-1)
  }

  return (
    <nav className={styles.nav}>
      <div
        className={styles.back}
        onClick={() => goBack()}
      >
        <div className={styles.arrow}>
          <Arrow />
        </div>
        <p>Back</p>
      </div>
      <h2 className={styles.title}>{title}</h2>
      <div
        className={styles.done}
        onClick={onDone}
      >
        <DoneArrow />
      </div>
    </nav>
  )
}

export default Navigation
