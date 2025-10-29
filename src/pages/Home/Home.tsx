import React from "react"
import styles from "./Home.module.scss"
import Top from "../../components/parts/home/Top/Top"
import Info from "../../components/parts/home/Info/Info"
import SelectServer from "../../components/parts/home/SelectServer/SelectServer"
import PowerButton from "../../components/parts/home/PowerButton/PowerButton"
import Regimes from "../../components/parts/home/Regimes/Regimes"

const Home: React.FC = () => {
  return (
    <main className={styles.main}>
      <Top />
      <Info />
      <SelectServer />
      <PowerButton />
      <Regimes />
    </main>
  )
}

export default Home
