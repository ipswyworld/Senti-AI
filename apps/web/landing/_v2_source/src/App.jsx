import { useState, useEffect, useRef, useCallback } from 'react';
import {
  IconMenu2,
  IconX,
  IconArrowRight,
  IconBrain,
  IconBuildingBank,
  IconShieldCheck,
  IconMessageChatbot,
  IconCalculator,
  IconTargetArrow,
  IconCheck,
  IconQuote,
  IconBrandTwitter,
  IconBrandLinkedin,
  IconBrandGithub,
  IconPlayerPlay,
  IconChevronRight,
  IconSparkles,
} from '@tabler/icons-react';

/* ─────────────────────────────────────────────────
   Scroll Reveal Hook
   ───────────────────────────────────────────────── */
function useReveal(staggerMs = 60) {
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
      { threshold: 0.12, rootMargin: '0px 0px -40px 0px' }
    );

    observer.observe(el);
    return () => observer.disconnect();
  }, [staggerMs]);

  return ref;
}

/* ─────────────────────────────────────────────────
   Navigation
   ───────────────────────────────────────────────── */
function Navigation() {
  const [scrolled, setScrolled] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 32);
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  useEffect(() => {
    if (mobileOpen) {
      document.body.style.overflow = 'hidden';
    } else {
      document.body.style.overflow = '';
    }
    return () => { document.body.style.overflow = ''; };
  }, [mobileOpen]);

  const navLinks = ['Products', 'Pricing', 'About', 'Blog'];

  return (
    <nav
      className={`fixed top-0 left-0 right-0 z-50 transition-all duration-500 ease-smooth ${
        scrolled ? 'pt-2' : 'pt-6'
      }`}
    >
      <div
        className={`section-container max-w-5xl transition-all duration-500 ease-smooth ${
          scrolled
            ? 'bg-background/80 backdrop-blur-xl border border-surfaceBorder/60 rounded-full shadow-lg shadow-black/20 py-2.5 px-6'
            : 'py-3 px-2'
        }`}
      >
        <div className="flex items-center justify-between">
          {/* Logo */}
          <a href="#" className="flex items-center gap-2 shrink-0" aria-label="Senti AI Home">
            <div className="w-8 h-8 rounded-lg bg-primary/15 border border-primary/25 flex items-center justify-center">
              <IconSparkles size={18} className="text-primary" />
            </div>
            <span className="text-lg font-bold tracking-tight text-textMain">Senti</span>
          </a>

          {/* Desktop links */}
          <div className="hidden md:flex items-center gap-1">
            {navLinks.map((link) => (
              <a
                key={link}
                href={`#${link.toLowerCase()}`}
                className="px-4 py-2 text-sm text-textMuted hover:text-textMain transition-colors duration-200 rounded-full hover:bg-white/[0.04]"
              >
                {link}
              </a>
            ))}
          </div>

          {/* Desktop CTA */}
          <div className="hidden md:block">
            <a
              href="#get-started"
              className="btn-primary text-xs px-5 py-2.5"
            >
              Get Started
            </a>
          </div>

          {/* Mobile hamburger */}
          <button
            onClick={() => setMobileOpen(!mobileOpen)}
            className="md:hidden p-2 text-textMuted hover:text-textMain transition-colors"
            aria-label={mobileOpen ? 'Close menu' : 'Open menu'}
          >
            {mobileOpen ? <IconX size={22} /> : <IconMenu2 size={22} />}
          </button>
        </div>
      </div>

      {/* Mobile menu */}
      <div
        className={`md:hidden fixed inset-0 top-0 z-40 bg-background/95 backdrop-blur-xl transition-all duration-400 ease-smooth ${
          mobileOpen ? 'opacity-100 pointer-events-auto' : 'opacity-0 pointer-events-none'
        }`}
      >
        <div className="flex flex-col items-center justify-center h-full gap-6">
          {navLinks.map((link) => (
            <a
              key={link}
              href={`#${link.toLowerCase()}`}
              onClick={() => setMobileOpen(false)}
              className="text-2xl font-semibold text-textMuted hover:text-textMain transition-colors"
            >
              {link}
            </a>
          ))}
          <a
            href="#get-started"
            onClick={() => setMobileOpen(false)}
            className="btn-primary mt-4 text-base px-8 py-3.5"
          >
            Get Started
          </a>
        </div>
      </div>
    </nav>
  );
}

/* ─────────────────────────────────────────────────
   Hero Geometric Mesh (CSS-only)
   ───────────────────────────────────────────────── */
function HeroMesh() {
  return (
    <div className="relative w-full h-full min-h-[360px] lg:min-h-[480px]" aria-hidden="true">
      {/* Base gradient orb */}
      <div
        className="absolute inset-0 rounded-3xl overflow-hidden"
        style={{
          background: 'radial-gradient(ellipse 80% 70% at 60% 40%, rgba(13,148,136,0.18) 0%, transparent 70%)',
        }}
      />

      {/* Geometric shapes */}
      <div
        className="absolute top-[15%] left-[10%] w-32 h-32 border border-primary/20 rounded-2xl"
        style={{ animation: 'mesh-drift 8s ease-in-out infinite', transform: 'rotate(12deg)' }}
      />
      <div
        className="absolute top-[35%] right-[15%] w-24 h-24 border border-accent/15 rounded-full"
        style={{ animation: 'float 6s ease-in-out infinite 1s' }}
      />
      <div
        className="absolute bottom-[20%] left-[25%] w-20 h-20 bg-primary/[0.06] rounded-xl"
        style={{ animation: 'mesh-drift 10s ease-in-out infinite 2s', transform: 'rotate(-8deg)' }}
      />
      <div
        className="absolute top-[10%] right-[30%] w-16 h-16 bg-accent/[0.05] rounded-lg"
        style={{ animation: 'float 7s ease-in-out infinite 0.5s', transform: 'rotate(25deg)' }}
      />
      <div
        className="absolute bottom-[35%] right-[10%] w-40 h-40 border border-primary/10 rounded-3xl"
        style={{ animation: 'mesh-drift 12s ease-in-out infinite 3s', transform: 'rotate(-15deg)' }}
      />

      {/* Inner gradient blobs */}
      <div className="absolute top-[20%] left-[30%] w-48 h-48 bg-primary/[0.08] rounded-full blur-3xl" />
      <div className="absolute bottom-[15%] right-[20%] w-36 h-36 bg-accent/[0.06] rounded-full blur-3xl" />

      {/* Grid pattern overlay */}
      <div
        className="absolute inset-0 opacity-[0.03]"
        style={{
          backgroundImage: `
            linear-gradient(rgba(248,250,252,0.3) 1px, transparent 1px),
            linear-gradient(90deg, rgba(248,250,252,0.3) 1px, transparent 1px)
          `,
          backgroundSize: '48px 48px',
        }}
      />

      {/* Floating dots */}
      <div className="absolute top-[50%] left-[50%] w-2 h-2 bg-primary/40 rounded-full" style={{ animation: 'float 5s ease-in-out infinite' }} />
      <div className="absolute top-[25%] left-[60%] w-1.5 h-1.5 bg-accent/40 rounded-full" style={{ animation: 'float 4s ease-in-out infinite 1.5s' }} />
      <div className="absolute bottom-[40%] left-[15%] w-2 h-2 bg-primary/30 rounded-full" style={{ animation: 'float 6s ease-in-out infinite 0.8s' }} />
    </div>
  );
}

/* ─────────────────────────────────────────────────
   Hero Section
   ───────────────────────────────────────────────── */
function Hero() {
  const ref = useReveal(80);

  return (
    <section
      ref={ref}
      className="reveal-section relative pt-32 sm:pt-40 pb-20 lg:pb-28 overflow-hidden"
      style={{
        background: 'radial-gradient(ellipse 60% 50% at 30% 40%, rgba(13,148,136,0.07) 0%, transparent 70%)',
      }}
    >
      <div className="section-container">
        <div className="grid lg:grid-cols-2 gap-12 lg:gap-8 items-center">
          {/* Left — Copy */}
          <div className="max-w-xl">
            <div className="reveal-child inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full bg-primary/[0.08] border border-primary/15 text-primary text-xs font-medium mb-7 tracking-wide">
              <IconSparkles size={14} />
              Now available across East Africa
            </div>

            <h1 className="reveal-child text-4xl sm:text-5xl lg:text-[3.5rem] font-extrabold leading-[1.1] tracking-tight text-balance mb-6">
              Financial Intelligence{' '}
              <span className="text-primary">for Every Kenyan</span>
            </h1>

            <p className="reveal-child text-base sm:text-lg text-textMuted leading-relaxed mb-10 max-w-md">
              AI-powered financial assistant that helps you budget, forecast, and make smarter decisions with your money.
            </p>

            <div className="reveal-child flex flex-wrap gap-4">
              <a href="#get-started" className="btn-primary gap-2 text-sm px-7 py-3.5">
                Start Free
                <IconArrowRight size={16} />
              </a>
              <a href="#demo" className="btn-ghost gap-2 text-sm px-7 py-3.5">
                <IconPlayerPlay size={16} />
                Watch Demo
              </a>
            </div>
          </div>

          {/* Right — Geometric mesh */}
          <div className="reveal-child hidden lg:block">
            <HeroMesh />
          </div>
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   Trust Bar
   ───────────────────────────────────────────────── */
function TrustBar() {
  const ref = useReveal(50);

  const institutions = [
    'KCB Group',
    'Equity Bank',
    'Safaricom',
    'Kenya Revenue Authority',
    'CMA Kenya',
    'NSE',
  ];

  return (
    <section ref={ref} className="reveal-section py-16 border-t border-surfaceBorder/40">
      <div className="section-container">
        <p className="reveal-child text-center text-xs font-medium tracking-widest uppercase text-textMuted/60 mb-10">
          Trusted by leading institutions
        </p>
        <div className="flex flex-wrap items-center justify-center gap-x-10 gap-y-5 sm:gap-x-14">
          {institutions.map((name) => (
            <span
              key={name}
              className="reveal-child text-sm sm:text-base font-semibold tracking-wide text-textMuted/30 select-none whitespace-nowrap"
            >
              {name}
            </span>
          ))}
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   Products Section
   ───────────────────────────────────────────────── */
const products = [
  {
    name: 'SentiAI Personal',
    tagline: 'Your AI financial advisor',
    accent: 'primary',
    accentHex: '#0D9488',
    icon: IconBrain,
    features: ['Smart budget tracking', 'Automated savings goals', 'Tax preparation help'],
  },
  {
    name: 'SentiBiz',
    tagline: 'Business finance, automated',
    accent: 'blue',
    accentHex: '#3B82F6',
    icon: IconBuildingBank,
    features: ['Payroll management', 'Financial reporting', 'Regulatory compliance'],
  },
  {
    name: 'Senti Institutional',
    tagline: 'Enterprise treasury & risk',
    accent: 'accent',
    accentHex: '#F59E0B',
    icon: IconShieldCheck,
    features: ['Treasury operations', 'Compliance monitoring', 'Predictive analytics'],
  },
];

function ProductCard({ product, index }) {
  const colorMap = {
    primary: {
      border: 'border-primary/20 hover:border-primary/40',
      bg: 'bg-primary/[0.06]',
      text: 'text-primary',
      glow: 'hover:shadow-[0_0_40px_rgba(13,148,136,0.08)]',
    },
    blue: {
      border: 'border-blue-500/20 hover:border-blue-500/40',
      bg: 'bg-blue-500/[0.06]',
      text: 'text-blue-400',
      glow: 'hover:shadow-[0_0_40px_rgba(59,130,246,0.08)]',
    },
    accent: {
      border: 'border-accent/20 hover:border-accent/40',
      bg: 'bg-accent/[0.06]',
      text: 'text-accent',
      glow: 'hover:shadow-[0_0_40px_rgba(245,158,11,0.08)]',
    },
  };

  const colors = colorMap[product.accent];
  const Icon = product.icon;

  return (
    <div
      className={`reveal-child group rounded-2xl border ${colors.border} bg-surface/50 p-[1px] transition-all duration-500 ease-smooth ${colors.glow}`}
    >
      <div className="rounded-[15px] bg-gradient-to-b from-surface/80 to-background/90 p-7 sm:p-8 h-full flex flex-col">
        {/* Icon */}
        <div className={`w-12 h-12 rounded-xl ${colors.bg} flex items-center justify-center mb-6`}>
          <Icon size={24} className={colors.text} strokeWidth={1.5} />
        </div>

        {/* Title */}
        <h3 className="text-lg font-bold text-textMain mb-1.5">{product.name}</h3>
        <p className="text-sm text-textMuted mb-6">{product.tagline}</p>

        {/* Features */}
        <ul className="space-y-3 mb-8 flex-1">
          {product.features.map((feat) => (
            <li key={feat} className="flex items-start gap-3 text-sm text-textMuted">
              <IconCheck size={16} className={`${colors.text} shrink-0 mt-0.5`} strokeWidth={2} />
              {feat}
            </li>
          ))}
        </ul>

        {/* Link */}
        <a
          href={`#${product.name.toLowerCase().replace(/\s/g, '-')}`}
          className={`inline-flex items-center gap-1.5 text-sm font-medium ${colors.text} group-hover:gap-2.5 transition-all duration-300`}
        >
          Learn more
          <IconChevronRight size={15} />
        </a>
      </div>
    </div>
  );
}

function Products() {
  const ref = useReveal(100);

  return (
    <section ref={ref} id="products" className="reveal-section py-24 lg:py-32">
      <div className="section-container">
        <div className="text-center mb-14 lg:mb-16">
          <h2 className="reveal-child text-3xl sm:text-4xl font-extrabold tracking-tight text-balance">
            Three products. One platform.
          </h2>
          <p className="reveal-child text-textMuted mt-4 max-w-lg mx-auto text-base">
            From personal finance to enterprise treasury, Senti covers it all.
          </p>
        </div>

        <div className="grid md:grid-cols-3 gap-5 lg:gap-6">
          {products.map((p, i) => (
            <ProductCard key={p.name} product={p} index={i} />
          ))}
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   How It Works
   ───────────────────────────────────────────────── */
const steps = [
  {
    num: '01',
    title: 'Ask anything',
    desc: 'Type your financial question in plain language — Senti understands context.',
    icon: IconMessageChatbot,
  },
  {
    num: '02',
    title: 'Senti calculates',
    desc: 'Processes through 500+ financial formulas with real-time data.',
    icon: IconCalculator,
  },
  {
    num: '03',
    title: 'Get answers',
    desc: 'Receive accurate, sourced results you can act on immediately.',
    icon: IconTargetArrow,
  },
];

function HowItWorks() {
  const ref = useReveal(120);

  return (
    <section ref={ref} className="reveal-section py-24 lg:py-32 relative">
      {/* Background accent */}
      <div
        className="absolute inset-0 pointer-events-none"
        style={{
          background: 'radial-gradient(ellipse 50% 40% at 50% 50%, rgba(13,148,136,0.04) 0%, transparent 70%)',
        }}
        aria-hidden="true"
      />

      <div className="section-container relative">
        <div className="text-center mb-14 lg:mb-20">
          <h2 className="reveal-child text-3xl sm:text-4xl font-extrabold tracking-tight text-balance">
            How Senti works
          </h2>
        </div>

        <div className="grid md:grid-cols-3 gap-8 lg:gap-6 relative">
          {/* Connecting line (desktop) */}
          <div className="hidden md:block absolute top-16 left-[20%] right-[20%] h-px bg-gradient-to-r from-transparent via-surfaceBorder to-transparent" aria-hidden="true" />

          {steps.map((step) => {
            const Icon = step.icon;
            return (
              <div key={step.num} className="reveal-child text-center relative">
                {/* Step number circle */}
                <div className="inline-flex items-center justify-center w-14 h-14 rounded-2xl bg-surface border border-surfaceBorder mb-6 relative z-10">
                  <Icon size={24} className="text-primary" strokeWidth={1.5} />
                </div>

                {/* Step number label */}
                <div className="text-xs font-bold tracking-widest text-primary/60 uppercase mb-3">
                  Step {step.num}
                </div>

                <h3 className="text-lg font-bold text-textMain mb-2">{step.title}</h3>
                <p className="text-sm text-textMuted leading-relaxed max-w-xs mx-auto">{step.desc}</p>
              </div>
            );
          })}
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   Pricing
   ───────────────────────────────────────────────── */
const tiers = [
  {
    name: 'Free',
    price: 'KES 0',
    period: '/month',
    desc: 'For getting started with financial AI.',
    features: ['50 queries per day', 'Basic financial formulas', '1 currency (KES)', 'Community support'],
    cta: 'Start Free',
    highlighted: false,
  },
  {
    name: 'Pro',
    price: 'KES 999',
    period: '/month',
    desc: 'For professionals who need the full toolkit.',
    features: ['Unlimited queries', 'All 500+ formulas', '180 currencies', 'Priority support', 'Export to PDF & Excel', 'API access (1K calls/mo)'],
    cta: 'Upgrade to Pro',
    highlighted: true,
  },
  {
    name: 'Enterprise',
    price: 'Custom',
    period: '',
    desc: 'For teams needing dedicated infrastructure.',
    features: ['Full API access', 'Dedicated support team', '99.9% SLA guarantee', 'Custom formula builder', 'SSO & audit logs', 'On-premise option'],
    cta: 'Contact Sales',
    highlighted: false,
  },
];

function PricingCard({ tier }) {
  return (
    <div
      className={`reveal-child relative rounded-2xl border p-[1px] transition-all duration-500 ease-smooth ${
        tier.highlighted
          ? 'border-primary/40 shadow-lg'
          : 'border-surfaceBorder/60 hover:border-surfaceBorder'
      }`}
      style={
        tier.highlighted
          ? { boxShadow: '0 0 50px rgba(13,148,136,0.12), 0 4px 24px rgba(0,0,0,0.3)' }
          : undefined
      }
    >
      {/* Highlighted badge */}
      {tier.highlighted && (
        <div className="absolute -top-3.5 left-1/2 -translate-x-1/2 z-10">
          <span className="px-4 py-1 text-xs font-bold tracking-wider uppercase bg-primary text-white rounded-full">
            Most Popular
          </span>
        </div>
      )}

      <div className={`rounded-[15px] p-7 sm:p-8 h-full flex flex-col ${
        tier.highlighted
          ? 'bg-gradient-to-b from-primary/[0.06] to-background/95'
          : 'bg-gradient-to-b from-surface/60 to-background/90'
      }`}>
        {/* Tier info */}
        <h3 className="text-base font-bold text-textMain mb-1">{tier.name}</h3>
        <p className="text-xs text-textMuted mb-5">{tier.desc}</p>

        {/* Price */}
        <div className="mb-7">
          <span className="text-3xl sm:text-4xl font-extrabold tracking-tight text-textMain">
            {tier.price}
          </span>
          {tier.period && (
            <span className="text-sm text-textMuted ml-1">{tier.period}</span>
          )}
        </div>

        {/* Features */}
        <ul className="space-y-3 mb-8 flex-1">
          {tier.features.map((feat) => (
            <li key={feat} className="flex items-start gap-3 text-sm text-textMuted">
              <IconCheck size={16} className="text-primary shrink-0 mt-0.5" strokeWidth={2} />
              {feat}
            </li>
          ))}
        </ul>

        {/* CTA */}
        <a
          href="#get-started"
          className={`w-full text-center py-3 rounded-full text-sm font-semibold transition-all duration-300 ease-spring ${
            tier.highlighted
              ? 'bg-primary text-white hover:brightness-110 hover:scale-[1.02] active:scale-[0.97]'
              : 'border border-surfaceBorder text-textMuted hover:border-primary/40 hover:text-textMain hover:scale-[1.02] active:scale-[0.97]'
          }`}
        >
          {tier.cta}
        </a>
      </div>
    </div>
  );
}

function Pricing() {
  const ref = useReveal(100);

  return (
    <section ref={ref} id="pricing" className="reveal-section py-24 lg:py-32">
      <div className="section-container">
        <div className="text-center mb-14 lg:mb-16">
          <h2 className="reveal-child text-3xl sm:text-4xl font-extrabold tracking-tight text-balance">
            Simple, transparent pricing
          </h2>
          <p className="reveal-child text-textMuted mt-4 max-w-md mx-auto text-base">
            Start free, scale when you need to. No hidden fees.
          </p>
        </div>

        <div className="grid md:grid-cols-3 gap-5 lg:gap-6 max-w-4xl mx-auto">
          {tiers.map((t) => (
            <PricingCard key={t.name} tier={t} />
          ))}
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   Testimonials
   ───────────────────────────────────────────────── */
const testimonials = [
  {
    quote: 'Senti helped me track my side hustle income and optimize my KRA tax filings. Saved me over KES 40,000 last year.',
    name: 'Amina Odhiambo',
    role: 'Freelance Consultant',
    company: 'Self-employed, Nairobi',
  },
  {
    quote: 'We replaced three separate finance tools with SentiBiz. Payroll, compliance, reporting — all in one place.',
    name: 'David Mwangi',
    role: 'CFO',
    company: 'Savanna Logistics Ltd',
  },
  {
    quote: 'The treasury module gives us real-time visibility across 12 currency positions. Nothing else in the market does this locally.',
    name: 'Faith Wanjiku',
    role: 'Treasury Manager',
    company: 'Pan-African Holdings',
  },
];

function Testimonials() {
  const ref = useReveal(100);

  return (
    <section ref={ref} className="reveal-section py-24 lg:py-32">
      <div className="section-container">
        <div className="text-center mb-14 lg:mb-16">
          <h2 className="reveal-child text-3xl sm:text-4xl font-extrabold tracking-tight text-balance">
            Trusted across Kenya
          </h2>
        </div>

        <div className="grid md:grid-cols-3 gap-5 lg:gap-6">
          {testimonials.map((t) => (
            <div
              key={t.name}
              className="reveal-child rounded-2xl border border-surfaceBorder/50 bg-surface/30 p-7 sm:p-8 flex flex-col"
            >
              {/* Quote icon */}
              <IconQuote size={28} className="text-primary/30 mb-5 -scale-x-100" strokeWidth={1.5} />

              {/* Quote text */}
              <p className="text-sm sm:text-[15px] text-textMuted leading-relaxed mb-8 flex-1">
                "{t.quote}"
              </p>

              {/* Author */}
              <div>
                <p className="text-sm font-semibold text-textMain">{t.name}</p>
                <p className="text-xs text-textMuted mt-0.5">
                  {t.role}, {t.company}
                </p>
              </div>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   CTA Section
   ───────────────────────────────────────────────── */
function CtaSection() {
  const ref = useReveal(80);

  return (
    <section ref={ref} className="reveal-section py-24 lg:py-32 relative overflow-hidden">
      {/* Background */}
      <div
        className="absolute inset-0"
        style={{
          background: 'linear-gradient(135deg, rgba(13,148,136,0.1) 0%, rgba(13,148,136,0.04) 40%, rgba(15,23,42,1) 100%)',
        }}
        aria-hidden="true"
      />
      <div
        className="absolute inset-0 opacity-[0.02]"
        style={{
          backgroundImage: `
            linear-gradient(rgba(248,250,252,0.4) 1px, transparent 1px),
            linear-gradient(90deg, rgba(248,250,252,0.4) 1px, transparent 1px)
          `,
          backgroundSize: '64px 64px',
        }}
        aria-hidden="true"
      />

      <div className="section-container relative text-center">
        <h2 className="reveal-child text-3xl sm:text-4xl lg:text-5xl font-extrabold tracking-tight text-balance max-w-2xl mx-auto">
          Ready to transform{' '}
          <span className="text-primary">your finances?</span>
        </h2>

        <p className="reveal-child text-base sm:text-lg text-textMuted mt-5 mb-10 max-w-md mx-auto">
          Join thousands of Kenyans already making smarter financial decisions with Senti.
        </p>

        <div className="reveal-child">
          <a href="#get-started" className="btn-primary text-base px-10 py-4 gap-2">
            Get Started Free
            <IconArrowRight size={18} />
          </a>
        </div>
      </div>
    </section>
  );
}

/* ─────────────────────────────────────────────────
   Footer
   ───────────────────────────────────────────────── */
const footerLinks = {
  Product: ['Personal', 'Business', 'Institutional', 'API Docs', 'Changelog'],
  Company: ['About', 'Careers', 'Press', 'Contact'],
  Resources: ['Blog', 'Help Center', 'Community', 'Status'],
  Legal: ['Privacy', 'Terms', 'Cookies', 'Licenses'],
};

function Footer() {
  return (
    <footer className="border-t border-surfaceBorder/40 pt-16 pb-10">
      <div className="section-container">
        {/* Link columns */}
        <div className="grid grid-cols-2 md:grid-cols-4 gap-10 mb-16">
          {Object.entries(footerLinks).map(([heading, links]) => (
            <div key={heading}>
              <h4 className="text-xs font-bold tracking-widest uppercase text-textMuted/50 mb-5">
                {heading}
              </h4>
              <ul className="space-y-3">
                {links.map((link) => (
                  <li key={link}>
                    <a
                      href={`#${link.toLowerCase().replace(/\s/g, '-')}`}
                      className="text-sm text-textMuted hover:text-textMain transition-colors duration-200"
                    >
                      {link}
                    </a>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>

        {/* Bottom bar */}
        <div className="pt-8 border-t border-surfaceBorder/30 flex flex-col sm:flex-row items-center justify-between gap-4">
          {/* Left */}
          <div className="flex items-center gap-3">
            <div className="w-7 h-7 rounded-md bg-primary/15 border border-primary/25 flex items-center justify-center">
              <IconSparkles size={14} className="text-primary" />
            </div>
            <span className="text-sm text-textMuted">
              © 2025 Senti AI. All rights reserved.
            </span>
          </div>

          {/* Center — Made in Nairobi */}
          <span className="text-xs text-textMuted/50 flex items-center gap-1.5">
            🇰🇪 Made in Nairobi
          </span>

          {/* Right — Social */}
          <div className="flex items-center gap-3">
            <a
              href="#twitter"
              className="w-9 h-9 rounded-full border border-surfaceBorder/50 flex items-center justify-center text-textMuted hover:text-textMain hover:border-primary/30 transition-all duration-200"
              aria-label="Senti AI on Twitter"
            >
              <IconBrandTwitter size={16} strokeWidth={1.5} />
            </a>
            <a
              href="#linkedin"
              className="w-9 h-9 rounded-full border border-surfaceBorder/50 flex items-center justify-center text-textMuted hover:text-textMain hover:border-primary/30 transition-all duration-200"
              aria-label="Senti AI on LinkedIn"
            >
              <IconBrandLinkedin size={16} strokeWidth={1.5} />
            </a>
            <a
              href="#github"
              className="w-9 h-9 rounded-full border border-surfaceBorder/50 flex items-center justify-center text-textMuted hover:text-textMain hover:border-primary/30 transition-all duration-200"
              aria-label="Senti AI on GitHub"
            >
              <IconBrandGithub size={16} strokeWidth={1.5} />
            </a>
          </div>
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
        <TrustBar />
        <Products />
        <HowItWorks />
        <Pricing />
        <Testimonials />
        <CtaSection />
      </main>
      <Footer />
    </div>
  );
}
