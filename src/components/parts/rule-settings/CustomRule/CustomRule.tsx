import React, { ChangeEvent, FormEvent, useState } from "react"
import styles from "./CustomRule.module.scss"
import ToggleSwitcher from "../../../UI/ToggleSwitcher/ToggleSwitcher"
import { IRule } from "../../../../types/IRule"
import CustomInput from "../../../UI/CustomInput/CustomInput"

const DEFAULT_DATA: IRule = {
  domainName: "",
  processName: "",
  ruleSet: "",
  IPCidr: "",
}

const CustomRule: React.FC = () => {
  const [data, setData] = useState<IRule>(DEFAULT_DATA)

  const handleFormSubmit = (e: FormEvent) => {
    e.preventDefault()
    console.log(data)
  }

  return (
    <form
      onSubmit={handleFormSubmit}
      className={styles.form}
    >
      <ToggleSwitcher
        title="Ru-region"
        placeholder="(auto rule set)"
      />
      <h2 className={styles.title}>Custom Rule Set</h2>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Domain Name"
          value={data.domainName}
          onChange={(e: ChangeEvent<HTMLInputElement>) =>
            setData({ ...data, domainName: e.target.value })
          }
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Process Name"
          value={data.processName}
          onChange={(e: ChangeEvent<HTMLInputElement>) =>
            setData({ ...data, processName: e.target.value })
          }
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="Rule Set"
          value={data.ruleSet}
          onChange={(e: ChangeEvent<HTMLInputElement>) =>
            setData({ ...data, ruleSet: e.target.value })
          }
        />
      </div>
      <div className={styles.field}>
        <CustomInput
          type="text"
          placeholder="IP Cidr"
          value={data.IPCidr}
          onChange={(e: ChangeEvent<HTMLInputElement>) =>
            setData({ ...data, IPCidr: e.target.value })
          }
        />
      </div>
    </form>
  )
}

export default CustomRule
