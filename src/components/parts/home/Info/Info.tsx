import React from "react"
import styles from "./Info.module.scss"
import { useTranslation } from "react-i18next"

const Info: React.FC = () => {
  const { t } = useTranslation()

  return (
    <div className={styles.info}>
      <div className={styles.subscription}>
        <h3>{t("subscription")}:</h3>
        <p className={styles.green}>Active</p>
      </div>
      <div className={styles.subDate}>
        <h3>{t("subscriptionDate")}:</h3>
        <p className={styles.green}>10.28.25</p>
      </div>
      <div className={styles.daysLeft}>
        <h3>{t("subscriptionDaysLeft")}:</h3>
        <p className={styles.red}>3 Days</p>
      </div>
    </div>
  )
}

export default Info
