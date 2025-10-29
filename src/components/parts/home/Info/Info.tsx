import React from "react"
import styles from "./Info.module.scss"

const Info: React.FC = () => {
  return (
    <div className={styles.info}>
      <div className={styles.subscription}>
        <h3>Subscription:</h3>
        <p className={styles.green}>Active</p>
      </div>
      <div className={styles.subDate}>
        <h3>Subscription Date:</h3>
        <p className={styles.green}>10.28.25</p>
      </div>
      <div className={styles.daysLeft}>
        <h3>Days Left:</h3>
        <p className={styles.red}>3 Days</p>
      </div>
    </div>
  )
}

export default Info
