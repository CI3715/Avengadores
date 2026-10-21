// SelectorTipoCuenta.tsx — Selector del tipo de cuenta con tres tarjetas (Efectivo, Banco, Billetera digital) que se comportan como botones de opción. Solo presenta y avisa la opción elegida.
import Icono from "../../componentes/comunes/Icono";
import { TIPOS_CUENTA } from "./tiposCuenta";
import type { TipoCuenta } from "../../tipos/cuenta";

interface SelectorTipoCuentaProps {
  valor: TipoCuenta;
  onCambiar: (tipo: TipoCuenta) => void;
  deshabilitado?: boolean;
}

function SelectorTipoCuenta({ valor, onCambiar, deshabilitado }: SelectorTipoCuentaProps) {
  return (
    <div className="selector-tipo" role="radiogroup" aria-label="Tipo de cuenta">
      {TIPOS_CUENTA.map((tipo) => {
        const elegido = tipo.valor === valor;
        return (
          <button
            key={tipo.valor}
            type="button"
            role="radio"
            aria-checked={elegido}
            className={elegido ? "selector-tipo-opcion selector-tipo-opcion--elegida" : "selector-tipo-opcion"}
            onClick={() => onCambiar(tipo.valor)}
            disabled={deshabilitado}
          >
            <Icono nombre={tipo.valor} tamano={20} />
            <span>{tipo.etiqueta}</span>
          </button>
        );
      })}
    </div>
  );
}

export default SelectorTipoCuenta
