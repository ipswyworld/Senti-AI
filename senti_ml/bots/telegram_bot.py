import os, json, logging, asyncio
import httpx
from telegram import Update, InlineKeyboardButton, InlineKeyboardMarkup
from telegram.ext import (
    Application, CommandHandler, MessageHandler,
    filters, ContextTypes, CallbackQueryHandler
)
from dotenv import load_dotenv

load_dotenv()

TELEGRAM_BOT_TOKEN = os.getenv("TELEGRAM_BOT_TOKEN", "")
SENTI_API_URL      = os.getenv("SENTI_API_URL", "http://localhost:8000")
CURRENCY_URL       = os.getenv("CURRENCY_WORKER_URL", "http://localhost:8311")

logger = logging.getLogger("telegram_bot")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "INFO").upper())


# ── AUTH HELPERS ─────────────────────────────────────────────

async def get_or_create_session(telegram_id: int, username: str = "") -> dict:
    """
    Get JWT for Telegram user.
    Registers if first time, logs in if existing.
    """
    async with httpx.AsyncClient(timeout=15) as client:
        phone_proxy = f"telegram:{telegram_id}"
        
        try:
            resp = await client.post(
                f"{SENTI_API_URL}/api/v2/auth/telegram/login",
                json={"telegram_id": telegram_id, "username": username}
            )
            if resp.status_code == 200:
                return resp.json()
        except Exception:
            pass
        
        resp = await client.post(
            f"{SENTI_API_URL}/api/v2/auth/telegram/register",
            json={"telegram_id": telegram_id, "name": username or "Telegram User"}
        )
        return resp.json() if resp.status_code == 200 else {}


async def call_senti(
    telegram_id: int,
    query:       str,
    token:       str,
) -> dict:
    """Send query to Senti backend."""
    async with httpx.AsyncClient(timeout=60) as client:
        resp = await client.post(
            f"{SENTI_API_URL}/api/v2/personal/process",
            json={"query": query},
            headers={"Authorization": f"Bearer {token}"},
        )
        return resp.json() if resp.status_code == 200 else {
            "response": "Samahani, kuna tatizo. Jaribu tena. / Sorry, try again."
        }


# ── COMMAND HANDLERS ─────────────────────────────────────────

async def start(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    user      = update.effective_user
    session   = await get_or_create_session(user.id, user.username or "")
    token     = session.get("token", "")

    keyboard = [
        [InlineKeyboardButton("💰 PAYE", callback_data="paye"),
         InlineKeyboardButton("💳 EMI",  callback_data="emi")],
        [InlineKeyboardButton("📊 PAR",  callback_data="par"),
         InlineKeyboardButton("💵 Currency", callback_data="convert")],
        [InlineKeyboardButton("📖 Help", callback_data="help")],
    ]

    await update.message.reply_text(
        f"🌟 *Welcome to Senti AI, {user.first_name}!*\n\n"
        "Kenya's finance intelligence on Telegram.\n\n"
        "Ask me anything in English or Swahili:\n"
        "• _\"Calculate PAYE for 75,000\"_\n"
        "• _\"EMI for KES 500,000 at 14% for 36 months\"_\n"
        "• _\"Hesabu TOT ya mauzo ya 182,400\"_\n\n"
        "Or use the quick buttons below 👇",
        reply_markup=InlineKeyboardMarkup(keyboard),
        parse_mode="Markdown",
    )


async def paye_command(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    args  = ctx.args
    if not args:
        await update.message.reply_text(
            "Usage: /paye [salary]\nExample: /paye 50000"
        )
        return
    salary  = args[0].replace(",", "")
    await _process_query(
        update, ctx,
        f"Calculate PAYE for KES {salary} gross salary"
    )


async def emi_command(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    args = ctx.args
    if len(args) < 3:
        await update.message.reply_text(
            "Usage: /emi [principal] [rate%] [months]\n"
            "Example: /emi 500000 14 36"
        )
        return
    await _process_query(
        update, ctx,
        f"EMI for KES {args[0]} at {args[1]}% for {args[2]} months"
    )


async def par_command(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    args = ctx.args
    if len(args) < 2:
        await update.message.reply_text(
            "Usage: /par [overdue] [total_portfolio]\n"
            "Example: /par 850000 10000000"
        )
        return
    await _process_query(
        update, ctx,
        f"PAR check: overdue KES {args[0]}, total portfolio KES {args[1]}"
    )


async def convert_command(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    args = ctx.args
    if len(args) < 3:
        await update.message.reply_text(
            "Usage: /convert [amount] [from] [to]\n"
            "Example: /convert 500 USD KES"
        )
        return
    amount, from_ccy, to_ccy = args[0], args[1].upper(), args[2].upper()

    async with httpx.AsyncClient(timeout=10) as client:
        try:
            resp = await client.post(
                f"{CURRENCY_URL}/currency/convert",
                json={"amount": float(amount), "from_ccy": from_ccy, "to_ccy": to_ccy}
            )
            data = resp.json()
            result_text = (
                f"💱 *Currency Conversion*\n\n"
                f"{amount} {from_ccy} = *{data.get('to_amount', '?'):,.2f} {to_ccy}*\n"
                f"Rate: 1 {from_ccy} = {data.get('rate', '?')} {to_ccy}\n"
                f"Via KES: {data.get('kes_equivalent', '?'):,.2f}\n"
                f"_Source: {data.get('source', 'live rates')}_"
            )
        except Exception:
            result_text = "Currency conversion failed. Try again."

    await update.message.reply_text(result_text, parse_mode="Markdown")


async def help_command(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    await update.message.reply_text(
        "📚 *Senti AI — Commands*\n\n"
        "*Tax:*\n"
        "/paye 50000 — PAYE calculation\n"
        "/paye 75000 — Another example\n\n"
        "*Finance:*\n"
        "/emi 500000 14 36 — Loan EMI\n"
        "/par 850000 10000000 — SACCO PAR\n\n"
        "*Currency:*\n"
        "/convert 500 USD KES\n"
        "/convert 100 EUR TZS\n\n"
        "*Or just ask in plain English/Swahili:*\n"
        "_\"Hesabu PAYE ya 75,000\"_\n"
        "_\"What is SHA for 85,000 salary?\"_\n\n"
        "🌐 Full app: app.senti.ai",
        parse_mode="Markdown",
    )


async def handle_message(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    """Handle all non-command text messages."""
    text = update.message.text or ""
    await _process_query(update, ctx, text)


async def handle_callback(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    """Handle inline keyboard button presses."""
    query    = update.callback_query
    data     = query.data
    await query.answer()

    prompts = {
        "paye":    "Send me your gross monthly salary.\nExample: 50000",
        "emi":     "Send: amount rate months\nExample: 500000 14 36",
        "par":     "Send: overdue total_portfolio\nExample: 850000 10000000",
        "convert": "Send: amount FROM TO\nExample: 500 USD KES",
        "help":    None,
    }

    if data == "help":
        await help_command(update, ctx)
        return

    prompt = prompts.get(data, "Ask me anything!")
    ctx.user_data["expecting"] = data
    await query.message.reply_text(f"📝 {prompt}")


async def handle_document(update: Update, ctx: ContextTypes.DEFAULT_TYPE):
    """Handle document uploads — forward to Senti document API."""
    user    = update.effective_user
    session = await get_or_create_session(user.id, user.username or "")
    token   = session.get("token", "")

    if not token:
        await update.message.reply_text("Please link your account first: app.senti.ai")
        return

    await update.message.reply_text("📥 Receiving document...")
    doc  = update.message.document
    file = await ctx.bot.get_file(doc.file_id)

    async with httpx.AsyncClient(timeout=30) as client:
        file_bytes = await file.download_as_bytearray()
        resp = await client.post(
            f"{SENTI_API_URL}/api/v2/documents/upload",
            files={"file": (doc.file_name, bytes(file_bytes), doc.mime_type)},
            headers={"Authorization": f"Bearer {token}"},
        )

    if resp.status_code == 200:
        data = resp.json()
        preview = data.get("extracted_text", "")[:300]
        await update.message.reply_text(
            f"✅ Document received: *{doc.file_name}*\n\n"
            f"Preview:\n_{preview}..._\n\n"
            "Ask me anything about this document!",
            parse_mode="Markdown",
        )
    else:
        await update.message.reply_text("Document upload failed. Try again.")


async def _process_query(
    update: Update,
    ctx:    ContextTypes.DEFAULT_TYPE,
    query:  str,
):
    """Core: send query to Senti, return response."""
    user    = update.effective_user
    session = await get_or_create_session(user.id, user.username or "")
    token   = session.get("token", "")

    if not token:
        await update.message.reply_text(
            "⚠️ Please create your account first:\n"
            "👉 app.senti.ai\n\n"
            "Then link your Telegram in the app."
        )
        return

    await ctx.bot.send_chat_action(
        chat_id=update.effective_chat.id,
        action="typing",
    )

    result = await call_senti(user.id, query, token)
    response = result.get("response", "Samahani, jaribu tena.")
    fee_used  = result.get("fee_used", False)

    if fee_used:
        text = f"✅ *Senti FEE Result*\n\n```\n{response}\n```"
    elif "0800 723 253" in response or "Befrienders" in response:
        text = f"🆘 {response}"
    else:
        text = response

    max_len = 4000
    if len(text) > max_len:
        parts = [text[i:i+max_len] for i in range(0, len(text), max_len)]
        for part in parts:
            await update.message.reply_text(part, parse_mode="Markdown")
    else:
        await update.message.reply_text(text, parse_mode="Markdown")

    keyboard = [
        [InlineKeyboardButton("🔄 New query", callback_data="new"),
         InlineKeyboardButton("📊 More tools", callback_data="help")],
    ]
    if fee_used:
        keyboard[0].insert(0, InlineKeyboardButton(
            "📥 Download Excel", callback_data=f"excel:{query[:50]}"
        ))

    await update.message.reply_text(
        "_What else can I help with?_",
        reply_markup=InlineKeyboardMarkup(keyboard),
        parse_mode="Markdown",
    )


def build_app() -> Application:
    if not TELEGRAM_BOT_TOKEN:
        raise ValueError("TELEGRAM_BOT_TOKEN not set in .env")

    app = Application.builder().token(TELEGRAM_BOT_TOKEN).build()
    app.add_handler(CommandHandler("start",   start))
    app.add_handler(CommandHandler("paye",    paye_command))
    app.add_handler(CommandHandler("emi",     emi_command))
    app.add_handler(CommandHandler("par",     par_command))
    app.add_handler(CommandHandler("convert", convert_command))
    app.add_handler(CommandHandler("help",    help_command))
    app.add_handler(MessageHandler(filters.Document.ALL, handle_document))
    app.add_handler(MessageHandler(filters.TEXT & ~filters.COMMAND, handle_message))
    app.add_handler(CallbackQueryHandler(handle_callback))
    return app


if __name__ == "__main__":
    app = build_app()
    logger.info("Senti Telegram Bot starting...")
    app.run_polling(allowed_updates=Update.ALL_TYPES)
