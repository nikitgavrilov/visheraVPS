// C:\Projects\current\Vishera\src\components\UI\PageTransition\PageTransition.tsx

import React, { useEffect } from "react"
import { motion } from "framer-motion"

interface PageTransitionProps {
  children: React.ReactNode
}

const animations = {
  initial: { opacity: 0, y: 10, scale: 0.98 },
  animate: { opacity: 1, y: 0, scale: 1 },
  exit: { opacity: 0, y: -10, scale: 0.98 },
}

const PageTransition: React.FC<PageTransitionProps> = ({ children }) => {
  // Сбрасываем скролл в начало при смене страницы
  useEffect(() => {
    window.scrollTo(0, 0)
  }, [])

  return (
    <motion.div
      variants={animations}
      initial="initial"
      animate="animate"
      exit="exit"
      transition={{ duration: 0.3, ease: "easeInOut" }} // Плавность и скорость
      style={{ width: "100%", height: "100%" }}
    >
      {children}
    </motion.div>
  )
}

export default PageTransition
