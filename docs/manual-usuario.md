# Manual de Usuario — Cuentas Claras

## 1. Libro Personal (100% Offline)
- **Cuentas:** Crea tus cuentas indicando nombre, tipo, moneda (`USD`, `VES`, `EUR`, `USDT` o monedas propias) y saldo inicial. La moneda de una cuenta no cambia después de creada.
- **Movimientos y Correcciones:** Registra ingresos y gastos. Si te equivocas en un monto o descripción, usa **Corregir movimiento**: el sistema conserva el registro original y crea un ajuste transparente.
- **Tasas y Patrimonio:** Registra tus tasas de cambio personales con fecha y fuente; el patrimonio consolidado se calcula en tu moneda base sin inventar tasas faltantes.

### Categorías, presupuestos e informe

- **Categorías.** Crea categorías de ingresos y gastos y agrupa las subcategorías debajo de una raíz. Usa **Archivadas** para consultar un registro histórico. Si una categoría está en uso, la interfaz puede ofrecer archivarla.
- **Presupuestos.** Define un monto en la moneda base y un umbral de aviso. Consulta meses anteriores en modo lectura. Los avisos aparecen al guardar un gasto que cruza el umbral o supera el límite.
- **Gasto por categoría.** Consulta el total por fechas y cuenta. El informe distingue el gasto directo del gasto que incluye subcategorías y muestra las tasas faltantes.
- **Sugerencias.** Al escribir la nota de un gasto manual, puedes aceptar la categoría sugerida o elegir otra. El motivo aparece debajo del selector.

Consulta también [la guía de la Entrega 9](frontend-entrega-9.md).

## 2. Cómo Compartir un Grupo y Sincronizar Cuotas
1. Inicia sesión o regístrate en la pestaña de **Cuenta / Servidor**.
2. Agrega amigos buscando por su **nombre de usuario exacto** y espera a que acepten tu solicitud.
3. Crea un **Grupo**, invita a tus amigos y registra gastos compartidos (en partes iguales, porcentajes o montos fijos).
4. En **Sincronización de Grupos**, asocia una cuenta local compatible a cada grupo y presiona **Sincronizar** para bajar tus cuotas al libro personal. Si estás sin conexión, los gastos de grupo se guardan en la **cola offline** y se envían al reconectar.
5. En **Mi cuenta para este grupo**, puedes elegir una categoría para las próximas cuotas o volver a **Otros gastos**. La preferencia se guarda en este dispositivo y las cuotas ya registradas conservan su categoría.

## 3. Copias de Seguridad y Sincronización entre Dispositivos
- Para respaldar o migrar tu libro, ve a **Configuración / Respaldos**, elige exportar con o sin frase de paso (cifrado `.ccbk`) e impórtalo en otro dispositivo sin duplicar movimientos.
- Para sincronización multi-dispositivo mediante carpeta compartida o repositorio Git, consulta el detalle paso a paso en [guia-sincronizacion.md](./guia-sincronizacion.md).
