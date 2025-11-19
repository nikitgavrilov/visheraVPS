// C:\Projects\current\Vishera\src\pages\Home\Home.tsx

import React, { useEffect } from "react"
import styles from "./Home.module.scss"
import Top from "../../components/parts/home/Top/Top"
import Info from "../../components/parts/home/Info/Info"
import SelectServer from "../../components/parts/home/SelectServer/SelectServer"
import PowerButton from "../../components/parts/home/PowerButton/PowerButton"
import Regimes from "../../components/parts/home/Regimes/Regimes"
import { useHomeConnection } from "../../hooks/tauri/useHomeConnection"
import { useServers } from "../../hooks/useServers"
import { useAppDispatch, useAppSelector } from "../../store/hooks"
import { setRegime } from "../../store/slices/connection.slice"
import {
  setServers,
  setServersLoading,
  setSelectedServerId,
} from "../../store/slices/servers.slice"
import { useSubscriptionInfo } from "../../hooks/tauri/useSubscriptionInfo"

const Home: React.FC = () => {
  const dispatch = useAppDispatch()

  // Серверы
  const { servers, loading: serversLoading, isEmpty, isUnauthorized } = useServers()
  const { selectedServerId } = useAppSelector(state => state.servers)

  // Синхронизация
  useEffect(() => {
    dispatch(setServersLoading(serversLoading))
    if (servers.length > 0) {
      dispatch(setServers(servers))
      if (!selectedServerId) {
        dispatch(setSelectedServerId(servers[0].id.toString()))
      }
    }
  }, [servers, serversLoading, selectedServerId, dispatch])

  // Подключение
  const {
    currentRegime,
    validationError,
    connectionError,
    isConnecting,
    isReconnecting,
    isDisabled, // Это true во время процессов (коннект/реконнект)
    handlePowerToggle,
    status,
  } = useHomeConnection()

  // Подписка
  const { isExpired } = useSubscriptionInfo()

  // 1. Блокировка для НАВИГАЦИИ (Top).
  // Настройки должны быть доступны, даже если подписка истекла.
  // Блокируем только если идет процесс подключения.
  const navigationDisabled = isConnecting || isReconnecting

  // 2. Блокировка для ФУНКЦИОНАЛА (Кнопка, Сервер, Режимы).
  // Блокируем, если идет процесс ИЛИ подписка истекла ИЛИ нет авторизации/сервера
  const functionalDisabled = isDisabled || isExpired

  const errorMessage = validationError || connectionError
  const errorType = validationError ? "validation" : "connection"

  return (
    <main className={styles.main}>
      {/* Top блокируется ТОЛЬКО процессами, но не подпиской */}
      <Top disabled={navigationDisabled} />

      <Info />

      <SelectServer
        loading={serversLoading}
        isEmpty={isEmpty}
        isUnauthorized={isUnauthorized}
        disabled={functionalDisabled}
      />

      <PowerButton
        isConnected={status?.connected || false}
        isConnecting={isConnecting}
        isReconnecting={isReconnecting}
        disabled={functionalDisabled}
        subscriptionExpired={isExpired}
        onPowerToggle={handlePowerToggle}
      />

      <Regimes
        disabled={functionalDisabled}
        currentRegime={currentRegime}
        onRegimeChange={regime => dispatch(setRegime(regime))}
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
