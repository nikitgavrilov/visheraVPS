// Info.tsx (упрощенная версия)
import React from "react"
import styles from "./Info.module.scss"
import { useTranslation } from "react-i18next"
import { useSubscriptionInfo } from "../../../../hooks/tauri/useSubscriptionUnfo"
import { useAuth } from "../../../../hooks/tauri/useAuth"

const Info: React.FC = () => {
  const { t } = useTranslation()
  const { subscriptionInfo, loading, error } = useSubscriptionInfo()
  const { isAuthenticated } = useAuth()

  const renderValue = (value: string, colorClass: string = styles.green) => (
    <p className={colorClass}>{value}</p>
  )

  const renderPlaceholder = () => <p className={styles.cross}>✗</p>
  const renderLoading = () => <p className={styles.loading}>...</p>
  const renderError = () => <p className={styles.error}>Error</p>

  // Определяем что отображать для каждого поля
  const getSubscriptionDisplay = () => {
    if (!isAuthenticated) return renderPlaceholder()
    if (loading) return renderLoading()
    if (error) return renderError()
    if (!subscriptionInfo) return renderPlaceholder()

    const statusColor =
      subscriptionInfo.status.toLowerCase() === "active" ? styles.green : styles.red
    return renderValue(t(subscriptionInfo.status) || subscriptionInfo.status, statusColor)
  }

  const getDateDisplay = () => {
    if (!isAuthenticated) return renderPlaceholder()
    if (loading) return renderLoading()
    if (error) return renderError()
    if (!subscriptionInfo) return renderPlaceholder()

    return renderValue(subscriptionInfo.date)
  }

  const getDaysLeftDisplay = () => {
    if (!isAuthenticated) return renderPlaceholder()
    if (loading) return renderLoading()
    if (error) return renderError()
    if (!subscriptionInfo) return renderPlaceholder()

    const daysColor = subscriptionInfo.daysLeft <= 7 ? styles.red : styles.green
    const daysText =
      subscriptionInfo.daysLeft === 1
        ? `${subscriptionInfo.daysLeft} ${t("day")}`
        : `${subscriptionInfo.daysLeft} ${t("days")}`

    return renderValue(daysText, daysColor)
  }

  return (
    <div className={styles.info}>
      <div className={styles.subscription}>
        <h3>{t("subscription")}:</h3>
        {getSubscriptionDisplay()}
      </div>
      <div className={styles.subDate}>
        <h3>{t("subscriptionDate")}:</h3>
        {getDateDisplay()}
      </div>
      <div className={styles.daysLeft}>
        <h3>{t("subscriptionDaysLeft")}:</h3>
        {getDaysLeftDisplay()}
      </div>
    </div>
  )
}

export default Info
