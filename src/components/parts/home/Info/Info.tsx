// components/parts/home/Info/Info.tsx
import React from "react"
import styles from "./Info.module.scss"
import { useTranslation } from "react-i18next"
import { useSubscriptionInfo } from "../../../../hooks/tauri/useSubscriptionUnfo"
import { useAuth } from "../../../../hooks/tauri/useAuth"

type DisplayValueProps = {
  value: string
  color?: "green" | "red"
}

const DisplayValue: React.FC<DisplayValueProps> = ({ value, color = "green" }) => (
  <p className={styles[color]}>{value}</p>
)

const DisplayPlaceholder: React.FC = () => <p className={styles.cross}>✗</p>
const DisplayLoading: React.FC = () => <p className={styles.loading}>...</p>
const DisplayError: React.FC = () => <p className={styles.error}>Error</p>

type InfoFieldProps = {
  label: string
  children: React.ReactNode
  className?: string
}

const InfoField: React.FC<InfoFieldProps> = ({ label, children, className = "" }) => (
  <div className={`${styles.field} ${className}`}>
    <h3>{label}</h3>
    {children}
  </div>
)

const Info: React.FC = () => {
  const { t } = useTranslation()
  const { subscriptionInfo, loading, error } = useSubscriptionInfo()
  const { isAuthenticated } = useAuth()

  const renderSubscriptionStatus = () => {
    if (!isAuthenticated) return <DisplayPlaceholder />
    if (loading) return <DisplayLoading />
    if (error) return <DisplayError />
    if (!subscriptionInfo) return <DisplayPlaceholder />

    const statusColor = subscriptionInfo.status.toLowerCase() === "active" ? "green" : "red"
    const statusText = t(subscriptionInfo.status) || subscriptionInfo.status

    return (
      <DisplayValue
        value={statusText}
        color={statusColor}
      />
    )
  }

  const renderSubscriptionDate = () => {
    if (!isAuthenticated) return <DisplayPlaceholder />
    if (loading) return <DisplayLoading />
    if (error) return <DisplayError />
    if (!subscriptionInfo) return <DisplayPlaceholder />

    return <DisplayValue value={subscriptionInfo.date} />
  }

  const renderDaysLeft = () => {
    if (!isAuthenticated) return <DisplayPlaceholder />
    if (loading) return <DisplayLoading />
    if (error) return <DisplayError />
    if (!subscriptionInfo) return <DisplayPlaceholder />

    const daysColor = subscriptionInfo.daysLeft <= 7 ? "red" : "green"
    const daysText =
      subscriptionInfo.daysLeft === 1
        ? `${subscriptionInfo.daysLeft} ${t("day")}`
        : `${subscriptionInfo.daysLeft} ${t("days")}`

    return (
      <DisplayValue
        value={daysText}
        color={daysColor}
      />
    )
  }

  return (
    <div className={styles.info}>
      <InfoField label={t("subscription")}>{renderSubscriptionStatus()}</InfoField>

      <InfoField label={t("subscriptionDate")}>{renderSubscriptionDate()}</InfoField>

      <InfoField label={t("subscriptionDaysLeft")}>{renderDaysLeft()}</InfoField>
    </div>
  )
}

export default Info
