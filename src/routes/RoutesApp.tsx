// C:\Projects\current\Vishera\src\routes\RoutesApp.tsx

import React, { lazy, useEffect, useRef } from "react"
import { Route, Routes, useNavigate, useLocation } from "react-router-dom"
import { AnimatePresence } from "framer-motion"
import { SnackbarProvider, useSnackbar } from "notistack"
import { useTranslation } from "react-i18next"
import { useThemeClass } from "../hooks/useThemeClass"
import ProtectedRoute from "./ProtectedRoute"
import LockScreen from "../pages/LockScreen/LockScreen"
import { useAuth } from "../hooks/tauri/useAuth"
import { useSubscriptionInfo } from "../hooks/tauri/useSubscriptionInfo"
import PageTransition from "../components/UI/PageTransition/PageTransition"
import PowerIcon from "../icons/general/PowerIcon"
import { isProcessElevated } from "../config/tauri.commands.config"
import { useAppUpdater } from "../hooks/useAppUpdater"
import { useAppSelector } from "../store/hooks"

import styles from "./RoutesApp.module.scss"

const Home = lazy(() => import("./../pages/Home/Home"))
const Settings = lazy(() => import("./../pages/Settings/Settings"))
const RuleSettings = lazy(() => import("./../pages/RuleSettings/RuleSettings"))
const ConnectionKey = lazy(() => import("./../pages/ConnectionKey/ConnectionKey"))

const AppLogic: React.FC = () => {
  useAppUpdater()
  return null
}

const AdminPermissionCheck: React.FC = () => {
  const { enqueueSnackbar } = useSnackbar()
  const { t } = useTranslation()
  const hasCheckedRef = useRef(false)

  useEffect(() => {
    if (hasCheckedRef.current) return
    hasCheckedRef.current = true

    const checkElevation = async () => {
      try {
        const isElevated = await isProcessElevated()
        if (!isElevated) {
          enqueueSnackbar(t("adminPrivilegesRequired"), {
            variant: "error",
            persist: true,
            key: "admin-check-notification",
            preventDuplicate: true,
            anchorOrigin: {
              vertical: "bottom",
              horizontal: "center",
            },
            className: styles.adminSnackbar,
          })
        }
      } catch (e) {
        console.error("Failed to check elevation:", e)
      }
    }
    checkElevation()
  }, [enqueueSnackbar, t])

  return null
}

// --- ОБНОВЛЕННЫЙ КОМПОНЕНТ ОВЕРЛЕЯ ---
const UpdateBlockingOverlay: React.FC = () => {
  const isUpdating = useAppSelector(state => state.system.isUpdating)
  const { t } = useTranslation()

  if (!isUpdating) return null

  return (
    <div className={styles.updateOverlay}>
      <div className={styles.overlayContent}>
        <div className={styles.updateIconWrapper}>
          <PowerIcon />
        </div>
        <p className={styles.updateText}>{t("pleaseWait") || "Please wait"}</p>
      </div>
    </div>
  )
}

const RoutesApp: React.FC = () => {
  useThemeClass()

  const navigate = useNavigate()
  const location = useLocation()

  const { isAuthenticated, loading: authLoading, initialized: authInitialized } = useAuth()
  const { isExpired, loading: subLoading } = useSubscriptionInfo()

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

  if (authLoading || !authInitialized) {
    return (
      <div
        style={{
          height: "100vh",
          width: "100%",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          backgroundColor: "var(--bg-color)",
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
    <SnackbarProvider
      maxSnack={3}
      preventDuplicate
    >
      <AppLogic />
      <AdminPermissionCheck />

      {/* Оверлей блокировки при обновлении */}
      <UpdateBlockingOverlay />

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
                  {route.protected ? (
                    <ProtectedRoute>{route.element}</ProtectedRoute>
                  ) : (
                    route.element
                  )}
                </PageTransition>
              }
            />
          ))}
        </Routes>
      </AnimatePresence>
    </SnackbarProvider>
  )
}

export default RoutesApp
