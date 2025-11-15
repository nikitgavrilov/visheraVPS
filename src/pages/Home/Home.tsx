// pages/Home.tsx
import React from "react"
import styles from "./Home.module.scss"
import Top from "../../components/parts/home/Top/Top"
import Info from "../../components/parts/home/Info/Info"
import SelectServer from "../../components/parts/home/SelectServer/SelectServer"
import PowerButton from "../../components/parts/home/PowerButton/PowerButton"
import Regimes from "../../components/parts/home/Regimes/Regimes"
import { useRegimeStorage } from "../../hooks/useRegimeStorage"
import { useHomeConnection } from "../../hooks/tauri/useHomeConnection"
import { useServers } from "../../hooks/useServers"
import { useSubscriptionInfo } from "../../hooks/tauri/useSubscriptionUnfo" // Добавляем импорт

const Home: React.FC = () => {
  const { currentRegime, handleRegimeChange } = useRegimeStorage()

  const {
    selectedServer,
    setSelectedServer,
    validationError,
    connectionError,
    isConnecting,
    isDisabled,
    handlePowerToggle,
    status,
    isReconnecting,
  } = useHomeConnection(currentRegime)

  const { servers, loading: serversLoading, isEmpty, isUnauthorized } = useServers()
  const { subscriptionInfo, loading: subscriptionLoading } = useSubscriptionInfo() // Добавляем подписку

  // Проверяем, истекла ли подписка
  const isSubscriptionExpired = subscriptionInfo?.status === "Expired"

  // Кнопка отключается если: обычные условия ИЛИ подписка истекла
  const finalIsDisabled = isDisabled || isSubscriptionExpired

  const errorMessage = validationError || connectionError
  const errorType = validationError ? "validation" : "connection"

  return (
    <main className={styles.main}>
      <Top disabled={isConnecting} />
      <Info />
      <SelectServer
        selectedServer={selectedServer}
        onServerSelect={setSelectedServer}
        servers={servers}
        loading={serversLoading}
        isEmpty={isEmpty}
        isUnauthorized={isUnauthorized}
        disabled={isConnecting}
      />
      <PowerButton
        isConnected={status?.connected || false}
        isConnecting={isConnecting}
        onPowerToggle={handlePowerToggle}
        disabled={finalIsDisabled} // Используем обновленный проп
        isReconnecting={isReconnecting}
        subscriptionExpired={isSubscriptionExpired} // Передаем информацию об истекшей подписке
      />
      <Regimes
        currentRegime={currentRegime}
        onRegimeChange={handleRegimeChange}
        disabled={isConnecting}
      />

      {errorMessage && (
        <div className={`${styles.error} ${styles[errorType]}`}>
          {errorType === "validation" ? "⚠️" : "🔴"} {errorMessage}
        </div>
      )}
    </main>
  )
}

export default Home
