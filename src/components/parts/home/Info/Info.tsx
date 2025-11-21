// C:\Projects\current\Vishera\src\components\parts\home\Info\Info.tsx

import React from "react"
import styles from "./Info.module.scss"
import { useTranslation } from "react-i18next"
import { useSubscriptionInfo } from "../../../../hooks/tauri/useSubscriptionInfo"
import { useAuth } from "../../../../hooks/tauri/useAuth"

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
  const { subscriptionInfo, loading, error } = useSubscriptionInfo()
  const { isAuthenticated } = useAuth()

  const renderContent = (contentResolver: () => React.ReactNode) => {
    if (!isAuthenticated) return <DisplayPlaceholder />
    // Если есть частичные данные, лучше показать их, чем лоадер
    if (loading && !subscriptionInfo) return <DisplayLoading />
    if (error) return <DisplayError />
    if (!subscriptionInfo) return <DisplayPlaceholder />
    return contentResolver()
  }

  return (
    <div className={styles.info}>
      {/* Статус */}
      <InfoField label={t("subscription")}>
        {renderContent(() => (
          <DisplayValue
            value={t(subscriptionInfo!.status) || subscriptionInfo!.status}
            color={subscriptionInfo!.status.toLowerCase() === "active" ? "green" : "red"}
          />
        ))}
      </InfoField>

      {/* Дата ПОКУПКИ (Start Date) */}
      <InfoField label={t("subscriptionDate")}>
        {renderContent(() => (
          // subscriptionInfo!.startDate содержит дату начала,
          // которую мы заполнили в useAuth.ts/subscription.slice.ts
          <DisplayValue value={subscriptionInfo!.startDate} />
        ))}
      </InfoField>

      {/* Оставшиеся дни */}
      <InfoField label={t("subscriptionDaysLeft")}>
        {renderContent(() => {
          const { daysLeft } = subscriptionInfo!

          // Исправление логики цвета: если 0 дней (последний день), лучше красный, чтобы привлечь внимание.
          // Если больше 7 дней - зеленый.
          const isLow = daysLeft <= 3

          return (
            <DisplayValue
              value={`${daysLeft} ${daysLeft === 1 || daysLeft === 0 ? t("day") : t("days")}`}
              color={isLow ? "red" : "green"}
            />
          )
        })}
      </InfoField>
    </div>
  )
}

export default Info
