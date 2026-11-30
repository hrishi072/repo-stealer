import { Moon, Sun, Eclipse } from 'lucide-react';
export type Theme = 'light' | 'dark' | 'amoled';
export function Appearance({value,onChange,expanded=false}:{value:Theme;onChange:(theme:Theme)=>void;expanded?:boolean}) {
 return <div className={`theme-switch ${expanded?'expanded':''}`} role="group" aria-label="Appearance">{([['light',Sun,'Light'],['dark',Moon,'Dark'],['amoled',Eclipse,'AMOLED']] as const).map(([theme,Icon,label])=><button key={theme} title={`${label} theme`} aria-label={`${label} theme`} aria-pressed={value===theme} onClick={()=>onChange(theme)}><Icon size={16}/>{expanded&&<span>{label}</span>}</button>)}</div>;
}
