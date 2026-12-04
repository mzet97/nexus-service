export type Locale = 'en-US' | 'pt-BR' | 'es-ES';

export const locales: { id: Locale; label: string }[] = [
    { id: 'en-US', label: 'English' },
    { id: 'pt-BR', label: 'Português' },
    { id: 'es-ES', label: 'Español' },
];

const dict = {
    'en-US': {
        tagline: 'Build your next SaaS with Rust, without rebuilding the foundations.',
        features: 'Features',
        pricing: 'Pricing',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Join Early Access',
        viewDemo: 'View live demo',
        logIn: 'Log in',
        registerSubmit: 'Create account',
        platformAdmin: 'Platform Admin',
        adminNote: 'Global operations — requires explicit platform privileges.',
        auditLogs: 'Audit Logs',
        recentAudit: 'Recent audit activity',
        noAudit: 'No audit entries yet.',
        organizationsCount: 'Organizations',
        usersCount: 'Users',
        activeSubs: 'Active / trialing subscriptions',

        password: 'Password',
        createAccount: 'Create an account',
        alreadyRegistered: 'Already registered?',
        newHere: 'New here?',
        rememberMe: 'Remember me',
        forgotPassword: 'Forgot password',
        forgotNote: "Enter your email and we'll send you a reset link.",
        sendResetLink: 'Send reset link',
        resetPassword: 'Reset password',
        verifyEmail: 'Verify your email',
        verifyNote: 'We sent a verification link to',
        resendLink: 'Resend verification link',

        dashboard: 'Dashboard',
        welcomeBack: 'Welcome back',
        yourProjects: 'Your projects',
        manageProjects: 'Manage projects',
        noProjects: 'No projects yet.',
        createOne: 'Create one',
        organizations: 'Organizations',
        projects: 'Projects',
        projectsCountOne: '{count} project',
        projectsCountOther: '{count} projects',
        create: 'Create',
        newProjectName: 'New project name',
        exampleModule: 'Example module — removable without affecting the SaaS foundation.',
        organizationsTitle: 'Organizations',
        organizationsNote: 'Organizations you belong to. Projects are scoped to your active organization.',
        newOrganizationName: 'New organization name',
        noOrganizations: 'No organizations yet.',
        switch: 'Switch',
        active: 'active',
        profile: 'Profile',
        profileNote: 'Manage your account details and password.',
        saveProfile: 'Save profile',
        changePassword: 'Change password',
        currentPassword: 'Current password',
        newPassword: 'New password',
        confirmPassword: 'Confirm password',
        updatePassword: 'Update password',
        name: 'Name',
        email: 'Email',
        logOut: 'Log out',
        backHome: 'Home',
        backDashboard: 'Dashboard',
    },
    'pt-BR': {
        tagline: 'Construa seu próximo SaaS com Rust, sem reconstruir as fundações.',
        features: 'Recursos',
        pricing: 'Preços',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Entrar no Early Access',
        viewDemo: 'Ver a demo ao vivo',
        logIn: 'Entrar',
        registerSubmit: 'Criar conta',
        platformAdmin: 'Administração da Plataforma',
        adminNote: 'Operações globais — exige privilégios explícitos de plataforma.',
        auditLogs: 'Registros de Auditoria',
        recentAudit: 'Atividade recente de auditoria',
        noAudit: 'Nenhum registro de auditoria ainda.',
        organizationsCount: 'Organizações',
        usersCount: 'Usuários',
        activeSubs: 'Assinaturas ativas / em trial',

        password: 'Senha',
        createAccount: 'Criar uma conta',
        alreadyRegistered: 'Já tem conta?',
        newHere: 'Novo por aqui?',
        rememberMe: 'Lembrar de mim',
        forgotPassword: 'Esqueci a senha',
        forgotNote: 'Digite seu e-mail e enviaremos um link de redefinição.',
        sendResetLink: 'Enviar link de redefinição',
        resetPassword: 'Redefinir senha',
        verifyEmail: 'Verifique seu e-mail',
        verifyNote: 'Enviamos um link de verificação para',
        resendLink: 'Reenviar link de verificação',

        dashboard: 'Painel',
        welcomeBack: 'Bem-vindo de volta',
        yourProjects: 'Seus projetos',
        manageProjects: 'Gerenciar projetos',
        noProjects: 'Nenhum projeto ainda.',
        createOne: 'Criar um',
        organizations: 'Organizações',
        projects: 'Projetos',
        projectsCountOne: '{count} projeto',
        projectsCountOther: '{count} projetos',
        create: 'Criar',
        newProjectName: 'Nome do novo projeto',
        exampleModule: 'Módulo de exemplo — removível sem afetar a fundação SaaS.',
        organizationsTitle: 'Organizações',
        organizationsNote:
            'Organizações das quais você faz parte. Os projetos são escopados para a sua organização ativa.',
        newOrganizationName: 'Nome da nova organização',
        noOrganizations: 'Nenhuma organização ainda.',
        switch: 'Trocar',
        active: 'ativa',
        profile: 'Perfil',
        profileNote: 'Gerencie os dados da conta e a senha.',
        saveProfile: 'Salvar perfil',
        changePassword: 'Alterar senha',
        currentPassword: 'Senha atual',
        newPassword: 'Nova senha',
        confirmPassword: 'Confirmar senha',
        updatePassword: 'Atualizar senha',
        name: 'Nome',
        email: 'E-mail',
        logOut: 'Sair',
        backHome: 'Início',
        backDashboard: 'Painel',
    },
    'es-ES': {
        tagline: 'Construye tu próximo SaaS con Rust, sin reconstruir los cimientos.',
        features: 'Funciones',
        pricing: 'Precios',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Unirse al Early Access',
        viewDemo: 'Ver la demo en vivo',
        logIn: 'Iniciar sesión',
        registerSubmit: 'Crear cuenta',
        platformAdmin: 'Administración de la Plataforma',
        adminNote: 'Operaciones globales — requiere privilegios explícitos de plataforma.',
        auditLogs: 'Registros de Auditoría',
        recentAudit: 'Actividad reciente de auditoría',
        noAudit: 'Aún no hay registros de auditoría.',
        organizationsCount: 'Organizaciones',
        usersCount: 'Usuarios',
        activeSubs: 'Suscripciones activas / en prueba',

        password: 'Contraseña',
        createAccount: 'Crear una cuenta',
        alreadyRegistered: '¿Ya tienes cuenta?',
        newHere: '¿Nuevo por aquí?',
        rememberMe: 'Recuérdame',
        forgotPassword: 'Olvidé mi contraseña',
        forgotNote: 'Ingresa tu correo y te enviaremos un enlace de restablecimiento.',
        sendResetLink: 'Enviar enlace de restablecimiento',
        resetPassword: 'Restablecer contraseña',
        verifyEmail: 'Verifica tu correo',
        verifyNote: 'Enviamos un enlace de verificación a',
        resendLink: 'Reenviar enlace de verificación',

        dashboard: 'Panel',
        welcomeBack: 'Bienvenido de nuevo',
        yourProjects: 'Tus proyectos',
        manageProjects: 'Gestionar proyectos',
        noProjects: 'Aún no hay proyectos.',
        createOne: 'Crear uno',
        organizations: 'Organizaciones',
        projects: 'Proyectos',
        projectsCountOne: '{count} proyecto',
        projectsCountOther: '{count} proyectos',
        create: 'Crear',
        newProjectName: 'Nombre del nuevo proyecto',
        exampleModule: 'Módulo de ejemplo — extraíble sin afectar la base SaaS.',
        organizationsTitle: 'Organizaciones',
        organizationsNote: 'Organizaciones a las que perteneces. Los proyectos se limitan a tu organización activa.',
        newOrganizationName: 'Nombre de la nueva organización',
        noOrganizations: 'Aún no hay organizaciones.',
        switch: 'Cambiar',
        active: 'activa',
        profile: 'Perfil',
        profileNote: 'Gestiona los datos de tu cuenta y la contraseña.',
        saveProfile: 'Guardar perfil',
        changePassword: 'Cambiar contraseña',
        currentPassword: 'Contraseña actual',
        newPassword: 'Nueva contraseña',
        confirmPassword: 'Confirmar contraseña',
        updatePassword: 'Actualizar contraseña',
        name: 'Nombre',
        email: 'Correo electrónico',
        logOut: 'Salir',
        backHome: 'Inicio',
        backDashboard: 'Panel',
    },
} as const;

export type MessageKey = keyof (typeof dict)['en-US'];

export function t(locale: Locale, key: MessageKey): string {
    return dict[locale][key] ?? dict['en-US'][key];
}

export function detectLocale(): Locale {
    if (typeof window === 'undefined') return 'en-US';
    const saved = window.localStorage.getItem('locale');
    if (saved === 'pt-BR' || saved === 'es-ES' || saved === 'en-US') return saved;
    const lang = window.navigator.language;
    if (lang.startsWith('pt')) return 'pt-BR';
    if (lang.startsWith('es')) return 'es-ES';
    return 'en-US';
}

export function saveLocale(locale: Locale) {
    window.localStorage.setItem('locale', locale);
    document.documentElement.lang = locale;
}

export function formatMoney(locale: Locale, minorUnits: number, currency: string): string {
    return new Intl.NumberFormat(locale, { style: 'currency', currency }).format(minorUnits / 100);
}

export function formatDate(locale: Locale, iso: string, timeZone = 'UTC'): string {
    return new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone }).format(new Date(iso));
}

export function plural(locale: Locale, count: number, forms: { one: string; other: string }): string {
    const rule = new Intl.PluralRules(locale).select(count);
    const template = rule === 'one' ? forms.one : forms.other;
    return template.replace('{count}', String(count));
}
