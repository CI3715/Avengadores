// TablaPatrimonio.tsx — Tabla "Detalle por cuenta" de la pantalla Patrimonio: cada cuenta con su saldo en su moneda.
// Las columnas "Tasa usada" y "En <moneda base>" solo aparecen cuando el núcleo envía la conversión por cuenta
// (campos saldo_convertido_formateado, tasa_usada_formateada, tasa_usada_detalle y falta_tasa).
// La interfaz no convierte ni calcula nada: muestra los textos que entrega el núcleo.
import Icono from "../../componentes/comunes/Icono";
import { etiquetaTipoCuenta } from "../mis-cuentas/tiposCuenta";
import type { CuentaPatrimonioDto } from "../../tipos/patrimonio";
import type { TipoCuenta } from "../../tipos/cuenta";

interface TablaPatrimonioProps {
  cuentas: CuentaPatrimonioDto[];
  monedaBase: string;                          // ej. "VES"
  tipoPorCuenta: Record<string, TipoCuenta>;   // tipo de cada cuenta (de listar_cuentas) mientras el núcleo no lo envíe aquí
}

function TablaPatrimonio({ cuentas, monedaBase, tipoPorCuenta }: TablaPatrimonioProps) {
  // ¿El núcleo ya envía la conversión por cuenta? Si no, se muestran solo cuenta y saldo
  const hayConversionPorCuenta = cuentas.some(
    (c) => c.saldo_convertido_formateado !== undefined || c.falta_tasa !== undefined,
  );

  return (
    <div className="tabla-patrimonio-contenedor">
      {/* Con conversión son 4 columnas; sin ella, solo cuenta y saldo ("--simple") */}
      <table className={hayConversionPorCuenta ? "tabla-patrimonio" : "tabla-patrimonio tabla-patrimonio--simple"}>
        {/* Ancho fijo de cada columna (en patrimonio.css), para repartir el espacio de forma pareja */}
        <colgroup>
          <col className="col-cuenta" />
          <col className="col-saldo" />
          {hayConversionPorCuenta && <col className="col-tasa" />}
          {hayConversionPorCuenta && <col className="col-convertido" />}
        </colgroup>
        <thead>
          <tr>
            {/* Cuenta a la izquierda, "En <base>" a la derecha y el resto centrado */}
            <th className="columna-izquierda">Cuenta</th>
            <th>Saldo</th>
            {hayConversionPorCuenta && <th>Tasa usada</th>}
            {hayConversionPorCuenta && <th className="columna-derecha">En {monedaBase}</th>}
          </tr>
        </thead>
        <tbody>
          {cuentas.map((cuenta) => {
            const tipo = cuenta.tipo ?? tipoPorCuenta[cuenta.cuenta_id];
            // Si la cuenta ya está en la moneda base no hay nada que convertir (solo se comparan códigos)
            const yaEnBase = cuenta.moneda === monedaBase;

            return (
              <tr key={cuenta.cuenta_id}>
                {/* Cuenta: ícono del tipo, nombre y "Efectivo · VES" */}
                <td className="columna-izquierda">
                  <div className="tabla-patrimonio-cuenta">
                    <span className="cuenta-icono">{tipo && <Icono nombre={tipo} />}</span>
                    <div>
                      <p className="tabla-patrimonio-nombre">{cuenta.nombre}</p>
                      <p className="tabla-patrimonio-detalle">
                        {tipo ? `${etiquetaTipoCuenta(tipo)} · ` : ""}
                        {cuenta.moneda}
                      </p>
                    </div>
                  </div>
                </td>

                {/* Saldo en la moneda de la cuenta */}
                <td className="monto">{cuenta.saldo_formateado}</td>

                {/* Tasa usada: sin conversión, falta tasa, o la tasa que aplicó el núcleo */}
                {hayConversionPorCuenta && (
                  <td>
                    {yaEnBase ? (
                      <>
                        <p>Sin conversión</p>
                        <p className="tabla-patrimonio-detalle">Ya está en {monedaBase}</p>
                      </>
                    ) : cuenta.falta_tasa ? (
                      <>
                        <span className="insignia insignia--sube">Falta tasa</span>
                        <p className="tabla-patrimonio-detalle">
                          {cuenta.moneda} → {monedaBase}
                        </p>
                      </>
                    ) : (
                      <>
                        <p>{cuenta.tasa_usada_formateada}</p>
                        <p className="tabla-patrimonio-detalle">{cuenta.tasa_usada_detalle}</p>
                      </>
                    )}
                  </td>
                )}

                {/* Saldo convertido a la moneda base ("—" si falta la tasa) */}
                {hayConversionPorCuenta && (
                  <td className="columna-derecha monto tabla-patrimonio-convertido">
                    {yaEnBase ? cuenta.saldo_formateado : cuenta.saldo_convertido_formateado ?? "—"}
                  </td>
                )}
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

export default TablaPatrimonio
