import { useState, useEffect, useRef } from 'react';
import {
  IconMenu2,
  IconX,
  IconArrowRight,
  IconCheck,
  IconMinus,
  IconArrowUpRight,
} from '@tabler/icons-react';

/* ─────────────────────────────────────────────────
   Real app URL. Placeholder until apps/web/personal
   has a public production domain - documented here
   rather than left as a dead "#" anchor.
   ───────────────────────────────────────────────── */
const APP_URL = import.meta.env.VITE_APP_URL || 'https://app.senti.ai';

/* ─────────────────────────────────────────────────
   Scroll Reveal Hook — variant controls which reveal
   class is toggled, so different sections get a
   treatment that fits what they are (fade for prose,
   rise for panels, scale for the hero device, line
   for the connecting timeline) rather than one
   uniform effect reused everywhere.
   ───────────────────────────────────────────────── */
function useReveal(variant = 'rise', staggerMs = 70) {
  const ref = useRef(null);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;

    const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (prefersReduced) {
      el.classList.add('revealed');
      el.querySelectorAll('.reveal-child').forEach((c) => c.classList.add('revealed'));
      return;
    }

    const observer = new IntersectionObserver(
      ([entry]) => {
        if (entry.isIntersecting) {
          el.classList.add('revealed');
          const children = el.querySelectorAll('.reveal-child');
          children.forEach((child, i) => {
            setTimeout(() => child.classList.add('revealed'), i * staggerMs);
          });
          observer.unobserve(el);
        }
      },
      { threshold: 0.12, rootMargin: '0px 0px -60px 0px' }
    );

    observer.observe(el);
    return () => observer.disconnect();
  }, [staggerMs]);

  return { ref, className: `reveal-${variant}` };
}

/* ─────────────────────────────────────────────────
   Wordmark — a simple ascent mark, not an icon-library
   glyph in a rounded box. Used in nav and footer.
   ───────────────────────────────────────────────── */
function Wordmark({ size = 'md' }) {
  const box = size === 'sm' ? 26 : 30;
  return (
    <span className="flex items-center gap-2.5 shrink-0">
      <svg width={box} height={box} viewBox="0 0 32 32" aria-hidden="true">
        <rect width="32" height="32" rx="8" fill="var(--color-primary-tint)" />
        <path
          d="M9 21 L16 8 L23 21"
          stroke="var(--color-primary)"
          strokeWidth="2.4"
          fill="none"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
      <span className="font-serif text-[19px] font-semibold tracking-tight text-ink">Senti</span>
    </span>
  );
}

/* ─────────────────────────────────────────────────
   Navigation
   ───────────────────────────────────────────────── */
function Navigation() {
  const [scrolled, setScrolled] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 24);
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  useEffect(() => {
    document.body.style.overflow = mobileOpen ? 'hidden' : '';
    return () => { document.body.style.overflow = ''; };
  }, [mobileOpen]);

  const navLinks = [
    { label: 'Products', href: '#products' },
    { label: 'How it works', href: '#how-it-works' },
    { label: 'Pricing', href: '#pricing' },
    { label: 'FAQ', href: '#faq' },
  ];

  return (
    <nav
      className={`fixed top-0 left-0 right-0 z-50 transition-all duration-400 ease-smooth ${
        scrolled ? 'bg-background/90 backdrop-blur-md border-b border-surfaceBorder' : 'border-b border-transparent'
      }`}
    >
      <div className="section-container">
        <div className="flex items-center justify-between h-16">
          <a href="#" aria-label="Senti AI home">
            <Wordmark />
          </a>

          <div className="hidden md:flex items-center gap-1">
            {navLinks.map((link) => (
              <a
                key={link.label}
                href={link.href}
                className="px-4 py-2 text-[14px] font-medium text-inkMuted hover:text-ink transition-colors duration-200"
              >
                {link.label}
              </a>
            ))}
          </div>

          <div className="hidden md:block">
            <a href={APP_URL} className="btn-primary text-[14px] px-5 py-2.5">
              Open Senti
            </a>
          </div>

          <button
            onClick={() => setMobileOpen(!mobileOpen)}
            className="md:hidden p-2 text-inkMuted hover:text-ink transition-colors"
            aria-label={mobileOpen ? 'Close menu' : 'Open menu'}
            aria-expanded={mobileOpen}
            aria-controls="mobile-menu"
          >
            {mobileOpen ? <IconX size={22} /> : <IconMenu2 size={22} />}
          </button>
        </div>
      </div>

      {/* `invisible` when closed takes the links out of the tab order and the accessibility
          tree; opacity-0 alone left four invisible, focusable links for keyboard users. */}
      <div
        id="mobile-menu"
        className={`md:hidden fixed inset-0 top-16 z-40 bg-background transition-opacity duration-300 ease-smooth ${
          mobileOpen ? 'opacity-100 pointer-events-auto' : 'invisible opacity-0 pointer-events-none'
        }`}
      >
        <div className="flex flex-col items-start gap-1 p-6">
          {navLinks.map((link) => (
            <a
              key={link.label}
              href={link.href}
              onClick={() => setMobileOpen(false)}
              className="w-full py-3 text-lg font-medium text-ink border-b border-surfaceBorder"
            >
              {link.label}
            </a>
          ))}
          <a
            href={APP_URL}
            onClick={() => setMobileOpen(false)}
            className="btn-primary mt-6 w-full text-base py-3.5"
          >
            Open Senti
          </a>
        </div>
      </div>
    </nav>
  );
}

/* ─────────────────────────────────────────────────
   Product Preview — a faithful, in-code reproduction
   of Senti Personal's real chat interface (matches
   apps/web/personal/src/components/MessageBubble.jsx's
   actual pattern: response_type badge + latency_ms,
   plain-text explanation, then a real structured
   table block for the computed figures - the same
   `blocks` mechanism built into core/api this session).
   The EMI figures shown are computed with the real
   amortization formula, not invented: P=500,000,
   r=13%/12 monthly, n=24 months.
   ───────────────────────────────────────────────── */
function ProductPreview() {
  const rows = [
    { label: 'Principal', value: 'KES 500,000' },
    { label: 'Rate', value: '13.0% p.a.' },
    { label: 'Term', value: '24 months' },
    { label: 'Monthly payment', value: 'KES 23,771' },
  ];

  return (
    <div className="rounded-2xl border border-surfaceBorder bg-surface shadow-[var(--shadow-elevated)] overflow-hidden">
      <div className="flex items-center gap-2 px-5 py-3.5 border-b border-surfaceBorder bg-surfaceRaised/60">
        <span className="w-2 h-2 rounded-full bg-primary" />
        <span className="text-[13px] font-medium text-inkMuted">Senti — Personal</span>
      </div>

      <div className="p-6 sm:p-7 flex flex-col gap-5">
        <div className="flex justify-end">
          <div className="max-w-[80%] rounded-2xl rounded-tr-sm bg-primaryTint px-4 py-2.5">
            <p className="text-[14.5px] text-ink leading-relaxed">
              What's the monthly payment on a 500,000 shilling loan at 13% for 24 months?
            </p>
          </div>
        </div>

        <div className="max-w-[92%]">
          <div className="flex items-center gap-2 mb-2">
            <span className="text-[10px] font-semibold tracking-wide text-primary bg-primaryTint px-1.5 py-0.5 rounded">
              FactOnly
            </span>
            <span className="text-[11px] text-inkFaint">142ms</span>
          </div>
          <p className="text-[14.5px] text-ink leading-relaxed mb-3">
            Your monthly payment works out to KES 23,771, using the standard reducing-balance
            amortization formula.
          </p>
          <div className="rounded-xl border border-surfaceBorder overflow-hidden">
            {rows.map((row, i) => (
              <div
                key={row.label}
                className={`flex items-center justify-between px-3.5 py-2 text-[13px] ${
                  i !== rows.length - 1 ? 'border-b border-surfaceBorder' : ''
                } ${i === rows.length - 1 ? 'bg-primaryTint/50' : ''}`}
              >
                <span className="text-inkMuted">{row.label}</span>
                <span className={`font-medium ${i === rows.length - 1 ? 'text-primaryDeep' : 'text-ink'}`}>
                  {row.value}
                </span>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

/* ─────────────────────────────────────────────────
   Hero
   ───────────────────────────────────────────────── */
function Hero() {
  const copy = useReveal('rise', 90);
  const preview = useReveal('scale');

  return (
    <section className="relative pt-32 sm:pt-40 pb-20 lg:pb-28">
      <div className="section-container">
        <div className="grid lg:grid-cols-[1.05fr_1fr] gap-14 lg:gap-10 items-center">
          <div ref={copy.ref} className={copy.className}>
            <h1 className="reveal-child font-serif text-[2.75rem] sm:text-[3.4rem] lg:text-[3.75rem] font-semibold leading-[1.08] tracking-[-0.02em] text-balance mb-6 text-ink">
              A financial mind for personal, business, and institutional Kenya.
            </h1>

            <p className="reveal-child text-[17px] sm:text-lg text-inkMuted leading-relaxed mb-9 max-w-lg text-pretty">
              Ask Senti a real question about money and get a computed, sourced answer:
              loan repayments, payroll, tax, treasury positions. Not a chatbot guessing at
              numbers, an engine that calculates them.
            </p>

            <div className="reveal-child flex flex-wrap gap-3.5">
              <a href={APP_URL} className="btn-primary gap-2 text-[15px] px-7 py-3.5">
                Open Senti
                <IconArrowRight size={17} />
              </a>
              <a href="#products" className="btn-ghost gap-2 text-[15px] px-7 py-3.5">
                See the products
              </a>
            </div>
          </div>

          <div ref={preview.ref} className={preview.className}>
            <ProductPreview />
          </div>
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   Products — asymmetric: Personal (the real, live
   product) gets featured weight; Business and
   Institutional are a paired secondary comparison,
   not three identical cards.
   ───────────────────────────────────────────────── */
function Products() {
  const heading = useReveal('fade');
  const layout = useReveal('rise', 90);

  return (
    <section id="products" className="py-24 lg:py-32 border-t border-surfaceBorder">
      <div className="section-container">
        <div ref={heading.ref} className={`${heading.className} max-w-xl mb-14 lg:mb-16`}>
          <h2 className="reveal-child font-serif text-[2rem] sm:text-[2.4rem] font-semibold tracking-[-0.01em] text-balance text-ink">
            One engine, three ways to use it.
          </h2>
          <p className="reveal-child text-inkMuted mt-3.5 text-[15.5px] leading-relaxed">
            The same calculation engine serves an individual budgeting their salary, a
            business running payroll, and a treasury desk tracking currency exposure.
          </p>
        </div>

        <div ref={layout.ref} className={`${layout.className} grid lg:grid-cols-[1.4fr_1fr] gap-5`}>
          {/* Featured: Personal */}
          <div className="reveal-child rounded-2xl border border-surfaceBorder bg-surface p-8 sm:p-10 flex flex-col justify-between">
            <div>
              <div className="flex items-center justify-between mb-5">
                <h3 className="font-serif text-[1.5rem] font-semibold text-ink">Senti Personal</h3>
                <span className="text-[11px] font-semibold text-primaryDeep bg-primaryTint px-2.5 py-1 rounded-full">
                  Live now
                </span>
              </div>
              <p className="text-[15px] text-inkMuted leading-relaxed max-w-md mb-7">
                Chat with Senti about your budget, transactions, and taxes. Every reply is
                grounded in a real calculation, not a language model's estimate.
              </p>
              <ul className="grid sm:grid-cols-2 gap-x-6 gap-y-2.5">
                {['Transaction ledger', 'Loan and tax calculators', 'Currency conversion', 'Multi-device sync'].map((f) => (
                  <li key={f} className="flex items-center gap-2.5 text-[14px] text-ink">
                    <IconCheck size={15} className="text-primary shrink-0" strokeWidth={2.25} />
                    {f}
                  </li>
                ))}
              </ul>
            </div>
            <a
              href={APP_URL}
              className="reveal-child inline-flex items-center gap-1.5 text-[14.5px] font-semibold text-primaryDeep mt-8 group"
            >
              Open Senti Personal
              <IconArrowUpRight size={16} className="transition-transform duration-300 group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
            </a>
          </div>

          {/* Secondary pair: Business + Institutional */}
          <div className="flex flex-col gap-5">
            <div className="reveal-child flex-1 rounded-2xl border border-surfaceBorder bg-surfaceRaised/50 p-7">
              <div className="flex items-center justify-between mb-3">
                <h3 className="text-[17px] font-semibold text-ink">Senti Business</h3>
                <span className="text-[11px] font-medium text-inkFaint">In development</span>
              </div>
              <p className="text-[14px] text-inkMuted leading-relaxed">
                Payroll, VAT and statutory filings, and financial reporting for Kenyan
                small and mid-sized businesses.
              </p>
            </div>
            <div className="reveal-child flex-1 rounded-2xl border border-surfaceBorder bg-surfaceRaised/50 p-7">
              <div className="flex items-center justify-between mb-3">
                <h3 className="text-[17px] font-semibold text-ink">Senti Institutional</h3>
                <span className="text-[11px] font-medium text-inkFaint">In development</span>
              </div>
              <p className="text-[14px] text-inkMuted leading-relaxed">
                Treasury operations, multi-currency exposure, and compliance monitoring
                for banks, SACCOs, and enterprise finance teams.
              </p>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   How It Works — a real 3-step sequence (order
   genuinely matters), presented as a connected
   timeline rather than three icon-in-a-box cards.
   ───────────────────────────────────────────────── */
const steps = [
  {
    num: '1',
    title: 'Ask in plain language',
    desc: 'No forms, no menus. Type a real financial question the way you would ask a person.',
  },
  {
    num: '2',
    title: 'Senti runs the calculation',
    desc: 'Your question is routed to the right formula and, where it applies, real market or tax data.',
  },
  {
    num: '3',
    title: 'You get a sourced answer',
    desc: 'The numbers, the method used, and how confident Senti is in the result.',
  },
];

function HowItWorks() {
  const heading = useReveal('fade');
  const timeline = useReveal('rise', 110);
  const line = useReveal('line');

  return (
    <section id="how-it-works" className="py-24 lg:py-32 border-t border-surfaceBorder bg-surfaceRaised/40">
      <div className="section-container">
        <div ref={heading.ref} className={`${heading.className} max-w-lg mb-16 lg:mb-20`}>
          <h2 className="reveal-child font-serif text-[2rem] sm:text-[2.4rem] font-semibold tracking-[-0.01em] text-ink">
            How it works
          </h2>
        </div>

        <div ref={timeline.ref} className={`${timeline.className} relative`}>
          <div
            ref={line.ref}
            className={`${line.className} hidden md:block absolute top-[13px] left-[8.5%] right-[8.5%] h-px bg-surfaceBorder`}
            aria-hidden="true"
          />
          <div className="grid md:grid-cols-3 gap-10 md:gap-8 relative">
            {steps.map((step) => (
              <div key={step.num} className="reveal-child">
                <div className="flex items-center gap-3 mb-4">
                  <span className="relative z-10 flex items-center justify-center w-7 h-7 rounded-full bg-primary text-onPrimary text-[13px] font-semibold shrink-0">
                    {step.num}
                  </span>
                  <div className="md:hidden h-px flex-1 bg-surfaceBorder" />
                </div>
                <h3 className="text-[16.5px] font-semibold text-ink mb-2">{step.title}</h3>
                <p className="text-[14.5px] text-inkMuted leading-relaxed max-w-[26ch]">{step.desc}</p>
              </div>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   Pricing — a real comparison table rather than
   three identical glowing cards. The recommended
   tier gets column emphasis, not a floating badge.
   ───────────────────────────────────────────────── */
const tiers = [
  { name: 'Free', price: 'KES 0', period: '/mo', cta: 'Open Senti', highlighted: false },
  { name: 'Pro', price: 'KES 999', period: '/mo', cta: 'Open Senti', highlighted: true },
  { name: 'Enterprise', price: 'Custom', period: '', cta: 'Contact sales', highlighted: false },
];

const featureRows = [
  { label: 'Daily queries', values: ['50 / day', 'Unlimited', 'Unlimited'] },
  { label: 'Financial formulas', values: ['Core set', 'All 500+', 'All 500+'] },
  { label: 'Currencies', values: ['KES only', '180 currencies', '180 currencies'] },
  { label: 'Export to PDF / Excel', values: [false, true, true] },
  { label: 'API access', values: [false, '1,000 calls / mo', 'Full access'] },
  { label: 'SSO and audit logs', values: [false, false, true] },
  { label: 'Dedicated support', values: [false, false, true] },
];

function Cell({ value }) {
  if (value === true) return <IconCheck size={17} className="text-primary mx-auto" strokeWidth={2.25} />;
  if (value === false) return <IconMinus size={15} className="text-inkFaint/50 mx-auto" strokeWidth={2} />;
  return <span className="text-[13.5px] text-ink">{value}</span>;
}

function Pricing() {
  const heading = useReveal('fade');
  const table = useReveal('rise');

  return (
    <section id="pricing" className="py-24 lg:py-32 border-t border-surfaceBorder">
      <div className="section-container">
        <div ref={heading.ref} className={`${heading.className} max-w-lg mb-14 lg:mb-16`}>
          <h2 className="reveal-child font-serif text-[2rem] sm:text-[2.4rem] font-semibold tracking-[-0.01em] text-ink">
            Straightforward pricing
          </h2>
          <p className="reveal-child text-inkMuted mt-3.5 text-[15.5px]">
            Start free. Upgrade when you need more than the basics.
          </p>
        </div>

        <div ref={table.ref} className={`${table.className} reveal-child overflow-x-auto`}>
          <table className="w-full border-collapse min-w-[640px]">
            <thead>
              <tr>
                <th className="text-left pb-5 pr-4 align-bottom"><span className="sr-only">Feature</span></th>
                {tiers.map((tier) => (
                  <th
                    key={tier.name}
                    className={`text-center pb-5 px-4 align-bottom rounded-t-xl ${
                      tier.highlighted ? 'bg-primaryTint' : ''
                    }`}
                  >
                    <div className="pt-5">
                      <div className="text-[15px] font-semibold text-ink mb-1">{tier.name}</div>
                      <div className="mb-1">
                        <span className="text-[26px] font-semibold text-ink">{tier.price}</span>
                        {tier.period && <span className="text-[13px] text-inkMuted ml-0.5">{tier.period}</span>}
                      </div>
                    </div>
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {featureRows.map((row, i) => (
                <tr key={row.label} className="border-t border-surfaceBorder">
                  <td className="py-3.5 pr-4 text-[14px] text-inkMuted">{row.label}</td>
                  {row.values.map((v, ti) => (
                    <td
                      key={ti}
                      className={`py-3.5 px-4 text-center ${tiers[ti].highlighted ? 'bg-primaryTint/50' : ''} ${
                        i === featureRows.length - 1 ? '' : ''
                      }`}
                    >
                      <Cell value={v} />
                    </td>
                  ))}
                </tr>
              ))}
              <tr>
                <td className="pt-6"></td>
                {tiers.map((tier) => (
                  <td
                    key={tier.name}
                    className={`pt-6 px-4 text-center rounded-b-xl ${tier.highlighted ? 'bg-primaryTint' : ''}`}
                  >
                    <div className="pb-6">
                      <a
                        href={tier.name === 'Enterprise' ? 'mailto:hello@senti.ai' : APP_URL}
                        className={tier.highlighted ? 'btn-primary text-[13.5px] px-5 py-2.5 w-full' : 'btn-ghost text-[13.5px] px-5 py-2.5 w-full'}
                      >
                        {tier.cta}
                      </a>
                    </div>
                  </td>
                ))}
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   FAQ — real gap closed (GEO pass): structured,
   citation-friendly Q&A content, grounded only in
   facts already stated elsewhere on this page (the
   pricing table's own feature rows, the product
   section's own copy) rather than inventing new
   claims for this section alone. Paired with
   FAQPage JSON-LD in index.html so generative-engine
   crawlers can extract these as discrete answers,
   not just prose to summarize.
   ───────────────────────────────────────────────── */
const faqs = [
  {
    q: 'What is Senti AI?',
    a: 'Senti AI is an AI-powered financial assistant for Kenya and East Africa. The same calculation engine serves personal budgeting, business finance (payroll, VAT, statutory filings, financial reporting), and institutional treasury and risk management.',
  },
  {
    q: 'Is Senti a chatbot, or does it do real calculations?',
    a: 'Senti runs real financial calculations - loan repayments, payroll, tax, treasury positions - rather than generating plausible-sounding numbers. Every reply is backed by the same calculation engine across personal, business, and institutional use.',
  },
  {
    q: 'How much does Senti cost?',
    a: 'Free (KES 0/mo) includes 50 queries/day, the core financial formula set, and KES-only calculations. Pro (KES 999/mo) adds unlimited queries, the full 500+ formula set, and all 180 supported currencies. Enterprise (custom pricing) adds SSO, audit logs, and dedicated support - contact hello@senti.ai.',
  },
  {
    q: 'Does Senti support currencies other than the Kenyan Shilling?',
    a: 'The Free tier is KES-only. Pro and Enterprise tiers support all 180 currencies.',
  },
  {
    q: 'Does Senti have an API?',
    a: 'Yes. Pro includes API access up to 1,000 calls/month; Enterprise includes full API access.',
  },
  {
    q: 'Who is Senti built for?',
    a: 'Three audiences on one platform: individuals budgeting personal income, businesses running payroll and tax/VAT compliance, and institutions (banks, SACCOs, treasury desks) tracking currency exposure and risk.',
  },
];

function FAQ() {
  const reveal = useReveal('fade');

  return (
    <section id="faq" className="py-24 lg:py-32 border-t border-surfaceBorder">
      <div className="section-container">
        <div ref={reveal.ref} className={`${reveal.className} max-w-xl mb-14`}>
          <h2 className="reveal-child font-serif text-[2rem] sm:text-[2.5rem] font-semibold tracking-[-0.01em] text-balance text-ink mb-4">
            Frequently asked questions
          </h2>
        </div>
        <dl className="max-w-2xl divide-y divide-surfaceBorder">
          {faqs.map((item) => (
            <div key={item.q} className="py-6 first:pt-0">
              <dt className="text-[15.5px] font-semibold text-ink mb-2">{item.q}</dt>
              <dd className="text-[14.5px] text-inkFaint leading-relaxed">{item.a}</dd>
            </div>
          ))}
        </dl>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   CTA Section
   ───────────────────────────────────────────────── */
function CtaSection() {
  const reveal = useReveal('rise', 90);

  return (
    <section className="py-24 lg:py-32 border-t border-surfaceBorder bg-ink">
      <div className="section-container">
        <div ref={reveal.ref} className={`${reveal.className} max-w-xl`}>
          <h2 className="reveal-child font-serif text-[2rem] sm:text-[2.5rem] font-semibold tracking-[-0.01em] text-balance text-background mb-5">
            See what Senti can do with your numbers.
          </h2>
          <p className="reveal-child text-[15.5px] text-background/70 leading-relaxed mb-9 max-w-md">
            No card required for the free tier. Ask a real question and see a real
            calculation come back.
          </p>
          <a href={APP_URL} className="reveal-child btn-primary gap-2 text-[15px] px-7 py-3.5 inline-flex">
            Open Senti
            <IconArrowRight size={17} />
          </a>
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   Footer — only real links. Company/Resources
   columns dropped entirely rather than shipping
   dead anchors to pages that don't exist yet.
   ───────────────────────────────────────────────── */
function Footer() {
  return (
    <footer className="border-t border-surfaceBorder pt-14 pb-10">
      <div className="section-container">
        <div className="flex flex-col sm:flex-row sm:items-start justify-between gap-10 mb-12">
          <div>
            <Wordmark size="sm" />
            <p className="text-[13.5px] text-inkMuted mt-3 max-w-[26ch] leading-relaxed">
              A calculation engine for personal, business, and institutional finance in Kenya.
            </p>
          </div>

          <div className="flex gap-14">
            <div>
              <h3 className="text-[11px] font-semibold tracking-wide uppercase text-inkFaint mb-3.5">
                Product
              </h3>
              <ul className="space-y-2.5">
                <li><a href="#products" className="text-[14px] text-inkMuted hover:text-ink transition-colors">Personal</a></li>
                <li><a href="#pricing" className="text-[14px] text-inkMuted hover:text-ink transition-colors">Pricing</a></li>
              </ul>
            </div>
            <div>
              <h3 className="text-[11px] font-semibold tracking-wide uppercase text-inkFaint mb-3.5">
                Legal
              </h3>
              <ul className="space-y-2.5">
                <li><span className="text-[14px] text-inkFaint">Privacy — coming soon</span></li>
                <li><span className="text-[14px] text-inkFaint">Terms — coming soon</span></li>
              </ul>
            </div>
          </div>
        </div>

        <div className="pt-6 border-t border-surfaceBorder flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3">
          <span className="text-[13px] text-inkFaint">© 2026 Senti AI. All rights reserved.</span>
          <span className="text-[13px] text-inkFaint">Made in Nairobi</span>
        </div>
      </div>
    </footer>
  );
}

/* ─────────────────────────────────────────────────
   App Root
   ───────────────────────────────────────────────── */
export default function App() {
  return (
    <div className="min-h-[100dvh] flex flex-col">
      <Navigation />
      <main className="flex-1">
        <Hero />
        <Products />
        <HowItWorks />
        <Pricing />
        <FAQ />
        <CtaSection />
      </main>
      <Footer />
    </div>
  );
}
