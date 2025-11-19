// C:\Projects\current\Vishera\src\components\parts\home\Info\Info.tsx

import React from "react"
import styles from "./Info.module.scss"
import { useTranslation } from "react-i18next"
import { useSubscriptionInfo } from "../../../../hooks/tauri/useSubscriptionInfo"
import { useAuth } from "../../../../hooks/tauri/useAuth"

// Утилитарные компоненты вынесены для читаемости
const DisplayValue = ({ value, color = "green" }: { value: string; color?: "green" | "red" }) => (
  <p className={styles[color]}>{value}</p>
)
const DisplayPlaceholder = () => <p className={styles.cross}>✗</p>
const DisplayLoading = () => <p className={styles.loading}>...</p>
const DisplayError = () => <p className={styles.error}>Error</p>

const InfoField = ({ label, children }: { label: string; children: React.ReactNode }) => (
  <div className={styles.field}>
    <h3>{label}</h3>
    {children}
  </div>
)

const Info: React.FC = () => {
  const { t } = useTranslation()
  // В идеале useSubscriptionInfo должен теперь брать данные из Redux
  const { subscriptionInfo, loading, error } = useSubscriptionInfo()
  const { isAuthenticated } = useAuth()

  const renderContent = (contentResolver: () => React.ReactNode) => {
    if (!isAuthenticated) return <DisplayPlaceholder />
    if (loading) return <DisplayLoading />
    if (error) return <DisplayError />
    if (!subscriptionInfo) return <DisplayPlaceholder />
    return contentResolver()
  }

  return (
    <div className={styles.info}>
      <InfoField label={t("subscription")}>
        {renderContent(() => (
          <DisplayValue
            value={t(subscriptionInfo!.status) || subscriptionInfo!.status}
            color={subscriptionInfo!.status.toLowerCase() === "active" ? "green" : "red"}
          />
        ))}
      </InfoField>

      <InfoField label={t("subscriptionDate")}>
        {renderContent(() => (
          <DisplayValue value={subscriptionInfo!.date} />
        ))}
      </InfoField>

      <InfoField label={t("subscriptionDaysLeft")}>
        {renderContent(() => {
          const { daysLeft } = subscriptionInfo!
          return (
            <DisplayValue
              value={`${daysLeft} ${daysLeft === 1 ? t("day") : t("days")}`}
              color={daysLeft <= 7 ? "red" : "green"}
            />
          )
        })}
      </InfoField>
    </div>
  )
}

export default Info
