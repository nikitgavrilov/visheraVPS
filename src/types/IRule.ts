export interface IRule {
  domainName: string
  processName: string
  ruleSet: string
  IPCidr: string
}

export interface ICustomRuleRequest {
  processNames: string[]
  customProcessNames: string[]
  domains: string[]
  ipCidrs: string[]
}
