// C:\Projects\current\Vishera\src\routes\RoutesApp.tsx

import React, { lazy, useEffect } from "react"
import { Route, Routes, useNavigate, useLocation } from "react-router-dom"
import { AnimatePresence } from "framer-motion"
import { useThemeClass } from "../hooks/useThemeClass"
import ProtectedRoute from "./ProtectedRoute"
import LockScreen from "../pages/LockScreen/LockScreen"
import { useAuth } from "../hooks/tauri/useAuth"
import { useSubscriptionInfo } from "../hooks/tauri/useSubscriptionInfo"
import PageTransition from "../components/UI/PageTransition/PageTransition"
import PowerIcon from "../icons/general/PowerIcon" // Импортируем иконку для сплэш-скрина
import { useAppUpdater } from "../hooks/useAppUpdater" // <-- Импорт хука обновлений

const Home = lazy(() => import("./../pages/Home/Home"))
const Settings = lazy(() => import("./../pages/Settings/Settings"))
const RuleSettings = lazy(() => import("./../pages/RuleSettings/RuleSettings"))
const ConnectionKey = lazy(() => import("./../pages/ConnectionKey/ConnectionKey"))

const RoutesApp: React.FC = () => {
  useThemeClass()
  const navigate = useNavigate()
  const location = useLocation()

  // <-- Инициализация системы проверки обновлений
  // Хук автоматически проверит версию при монтировании компонента
  useAppUpdater()

  const { isAuthenticated, loading: authLoading, initialized: authInitialized } = useAuth()
  const { isExpired, loading: subLoading } = useSubscriptionInfo()

  // Логика редиректов
  useEffect(() => {
    if (authLoading || !authInitialized) return
    const hasSkipped = sessionStorage.getItem("skipLockScreen") === "true"
    if (location.pathname === "/lock-screen") return

    const shouldLock = !isAuthenticated || (isAuthenticated && !subLoading && isExpired)

    if (shouldLock && !hasSkipped) {
      navigate("/lock-screen")
    }
  }, [
    isAuthenticated,
    authLoading,
    authInitialized,
    isExpired,
    subLoading,
    location.pathname,
    navigate,
  ])

  const navigationRoutes = [
    { path: "/", element: <Home /> },
    { path: "/lock-screen", element: <LockScreen /> },
    { path: "/settings", element: <Settings /> },
    {
      path: "/rules",
      element: <RuleSettings />,
      protected: true,
    },
    { path: "/connection-key", element: <ConnectionKey /> },
  ]

  // --- ИСПРАВЛЕНИЕ: SPLASH SCREEN ---
  // Пока авторизация не инициализирована, показываем логотип по центру
  // Это предотвращает мигание "Не авторизован"
  if (authLoading || !authInitialized) {
    return (
      <div
        style={{
          height: "100vh",
          width: "100%",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          backgroundColor: "var(--bg-color)", // Используем цвет темы
          color: "var(--text-color)",
        }}
      >
        <div
          style={{
            width: "80px",
            height: "80px",
            animation: "pulse 1.5s infinite ease-in-out",
          }}
        >
          {/* Используем вашу иконку или LoadingSpinner */}
          <PowerIcon />
        </div>
        <style>{`
          @keyframes pulse {
            0% { transform: scale(0.95); opacity: 0.8; }
            50% { transform: scale(1.05); opacity: 1; }
            100% { transform: scale(0.95); opacity: 0.8; }
          }
        `}</style>
      </div>
    )
  }

  return (
    <AnimatePresence mode="wait">
      <Routes
        location={location}
        key={location.pathname}
      >
        {navigationRoutes.map(route => (
          <Route
            key={route.path}
            path={route.path}
            element={
              <PageTransition>
                {route.protected ? <ProtectedRoute>{route.element}</ProtectedRoute> : route.element}
              </PageTransition>
            }
          />
        ))}
      </Routes>
    </AnimatePresence>
  )
}

export default RoutesApp