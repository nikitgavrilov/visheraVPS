import React, { lazy } from "react"
import { Route, Routes } from "react-router-dom"
import { useThemeClass } from "../hooks/useThemeClass"

const Home = lazy(() => import("./../pages/Home/Home"))
const Settings = lazy(() => import("./../pages/Settings/Settings"))
const RuleSettings = lazy(() => import("./../pages/RuleSettings/RuleSettings"))
const ConnectionKey = lazy(() => import("./../pages/ConnectionKey/ConnectionKey"))

const RoutesApp: React.FC = () => {
  useThemeClass()

  const navigationRoutes = [
    { path: "/", element: <Home /> },
    { path: "/settings", element: <Settings /> },
    { path: "/rules", element: <RuleSettings /> },
    { path: "/connection-key", element: <ConnectionKey /> },
  ]

  return (
    <Routes>
      {navigationRoutes.map(route => (
        <Route
          key={route.path}
          path={route.path}
          element={route.element}
        />
      ))}
    </Routes>
  )
}

export default RoutesApp
