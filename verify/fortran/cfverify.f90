! SPDX-License-Identifier: GPL-3.0-or-later
! cfverify.f90: verificador independiente de Bforthen (fases 0.6 y 1.x).
!
! Proceso aparte del núcleo: un error en Rust o en Zig no puede «confirmarse a sí mismo».
!
! 1. Fracciones continuas: aritmética real(16) (113 bits, ~34 cifras) de gfortran, con las
!    constantes calculadas por fórmulas DISTINTAS de las del kernel Zig:
!      e = exp(1), pi = 4 atan(1), zeta2 = pi^2/6, ln2 = log(2),
!      zeta3 = suma directa de 1/k^3 con corrección de Euler-Maclaurin.
! 2. Algoritmos de multiplicación de matrices: se desarrolla el tensor del algoritmo,
!    T = suma de u_t (x) v_t (x) w_t, con operaciones de arrays en enteros de 64 bits, y se
!    compara con el tensor de la multiplicación (ecuaciones de Brent), sin código de Rust.
!
! Protocolo (texto, una petición por línea en la entrada estándar):
!   CF <na> <a_0 ... a_na-1> <nb> <b_0 ... b_nb-1> <constante> <p> <q> <r> <s>
!        →  OK <cifras> <valor>   |   FAIL <motivo>
!      que afirma: a(0) + b(1)/(a(1) + b(2)/(a(2) + ...)) = (p + q c)/(r + s c),
!      con a(n) = a_0 + a_1 n + ..., b(n) = b_0 + b_1 n + ...
!   BR <n> <m> <p> <r> <coeficientes>      (o BQ <n> <m> <p> <r> <d> <coeficientes>)
!        →  OK   |   FAIL <motivo>   |   FAIL <a> <b> <c> <valor>
!      que afirma: los r productos multiplican una matriz n×m por una m×p. Coeficientes
!      término a término: u (n·m, A por filas), v (m·p, B), w (n·p, C); la primera
!      ecuación que no se cumple se da con índices desde 0.
program cfverify
    implicit none
    integer, parameter :: qp = selected_real_kind(33, 4931)
    integer, parameter :: i8 = selected_int_kind(18)
    integer, parameter :: maxc = 16
    integer, parameter :: n0 = 1024, levels = 8, win = 32
    character(len=4) :: tag
    character(len=:), allocatable :: line
    integer :: na, nb, ios
    integer(i8) :: a(maxc), b(maxc)

    do
        call get_line(line, ios)
        if (ios /= 0) exit
        read (line, *, iostat=ios) tag
        if (ios /= 0) then
            write (*, '(A)') 'FAIL peticion no valida'
        else if (tag == 'CF') then
            call cf_request(line)
        else if (tag == 'BR' .or. tag == 'BQ') then
            call brent_request(line, tag == 'BQ')
        else
            write (*, '(A)') 'FAIL peticion no valida'
        end if
        flush (6)
    end do

contains

    ! Una línea completa de la entrada, de cualquier longitud (un algoritmo 5×5×5 son miles
    ! de coeficientes).
    subroutine get_line(buf, ios)
        character(len=:), allocatable, intent(out) :: buf
        integer, intent(out) :: ios
        character(len=4096) :: chunk
        integer :: sz
        buf = ''
        do
            read (*, '(A)', advance='no', iostat=ios, size=sz) chunk
            buf = buf//chunk(1:sz)
            if (ios /= 0) exit
        end do
        if (is_iostat_eor(ios)) ios = 0
    end subroutine

    subroutine cf_request(text)
        character(len=*), intent(in) :: text
        character(len=16) :: cname
        integer(i8) :: p, q, r, s
        real(qp) :: c, v, err, target
        logical :: ok
        integer :: i, ios
        read (text, *, iostat=ios) tag, na, (a(i), i=1, min(na, maxc)), nb, &
            (b(i), i=1, min(nb, maxc)), cname, p, q, r, s
        if (ios /= 0 .or. na < 1 .or. nb < 1 .or. na > maxc .or. nb > maxc) then
            write (*, '(A)') 'FAIL peticion no valida'
            return
        end if
        c = constant(trim(cname), ok)
        if (.not. ok) then
            write (*, '(A)') 'FAIL constante desconocida'
            return
        end if
        call estimate(v, err, ok)
        if (.not. ok) then
            write (*, '(A)') 'FAIL no converge'
            return
        end if
        target = (real(p, qp) + real(q, qp)*c)/(real(r, qp) + real(s, qp)*c)
        write (*, '(A,F7.2,1X,ES42.33)') 'OK ', ndigits(v, target), v
    end subroutine

    ! Ecuaciones de Brent: T(a, b, c) = suma_t u_t(a) v_t(b) w_t(c) debe valer d si
    ! a = (i, k), b = (k, j), c = (i, j), y 0 en otro caso. d = 1 (BR), o la escala dada (BQ:
    ! algoritmo con coeficientes racionales escalado a enteros).
    subroutine brent_request(text, scaled)
        character(len=*), intent(in) :: text
        logical, intent(in) :: scaled
        integer :: n, m, p, r, nm, mp, np, t, i, k, j, ib, ic, ios
        integer(i8) :: d
        integer(i8), allocatable :: co(:), x(:, :)
        integer(i8), allocatable :: tt(:, :, :)
        integer :: bad(3)
        d = 1
        if (scaled) then
            read (text, *, iostat=ios) tag, n, m, p, r, d
        else
            read (text, *, iostat=ios) tag, n, m, p, r
        end if
        if (ios /= 0 .or. d < 1 .or. n < 1 .or. m < 1 .or. p < 1 .or. r < 0 &
            .or. n*m > 1024 .or. m*p > 1024 .or. n*p > 1024 .or. r > 100000) then
            write (*, '(A)') 'FAIL peticion no valida'
            return
        end if
        nm = n*m
        mp = m*p
        np = n*p
        allocate (co(r*(nm + mp + np)))
        if (scaled) then
            read (text, *, iostat=ios) tag, n, m, p, r, d, co
        else
            read (text, *, iostat=ios) tag, n, m, p, r, co
        end if
        if (ios /= 0) then
            write (*, '(A)') 'FAIL faltan coeficientes'
            return
        end if
        ! columna t: los coeficientes del término t (u, luego v, luego w)
        x = reshape(co, [nm + mp + np, r])
        allocate (tt(nm, mp, np))
        tt = 0
        do t = 1, r
            do ic = 1, np
                if (x(nm + mp + ic, t) == 0) cycle
                do ib = 1, mp
                    if (x(nm + ib, t) == 0) cycle
                    tt(:, ib, ic) = tt(:, ib, ic) &
                        + x(nm + mp + ic, t)*x(nm + ib, t)*x(1:nm, t)
                end do
            end do
        end do
        ! restar el tensor de la multiplicación: debe quedar todo a cero
        do i = 0, n - 1
            do k = 0, m - 1
                do j = 0, p - 1
                    tt(i*m + k + 1, k*p + j + 1, i*p + j + 1) = &
                        tt(i*m + k + 1, k*p + j + 1, i*p + j + 1) - d
                end do
            end do
        end do
        if (all(tt == 0)) then
            write (*, '(A)') 'OK'
        else
            ! primera ecuación incumplida (índices desde 0) y el valor que da el algoritmo:
            ! lo que queda más d si la entrada (a, b, c) del tensor de la multiplicación es 1
            bad = first_nonzero(tt) - 1
            write (*, '(A,3(1X,I0),1X,I0)') 'FAIL', bad, tt(bad(1) + 1, bad(2) + 1, bad(3) + 1) &
                + merge(d, 0_i8, mod(bad(1), m) == bad(2)/p .and. bad(1)/m == bad(3)/p &
                .and. mod(bad(2), p) == mod(bad(3), p))
        end if
    end subroutine

    ! Posición (desde 1) de la primera entrada no nula, en el orden de memoria de Fortran.
    function first_nonzero(tt) result(pos)
        integer(i8), intent(in) :: tt(:, :, :)
        integer :: pos(3), ia, ib, ic
        pos = 1
        do ic = 1, size(tt, 3)
            do ib = 1, size(tt, 2)
                do ia = 1, size(tt, 1)
                    if (tt(ia, ib, ic) /= 0) then
                        pos = [ia, ib, ic]
                        return
                    end if
                end do
            end do
        end do
    end function

    real(qp) function poly(cf, nc, x)
        integer(i8), intent(in) :: cf(:)
        integer, intent(in) :: nc
        real(qp), intent(in) :: x
        integer :: k
        poly = 0
        do k = nc, 1, -1
            poly = poly*x + real(cf(k), qp)
        end do
    end function

    ! Convergentes hacia delante, promediado repetido de win+1 convergentes en cada
    ! profundidad n0·2^j y extrapolación de Richardson entre profundidades.
    subroutine estimate(val, er, good)
        real(qp), intent(out) :: val, er
        logical, intent(out) :: good
        real(qp) :: w(0:win, 0:levels - 1), e(0:levels - 1)
        real(qp) :: pp, qq, p1, q1, pn, qn, an, bn, m, x, pw, diag, prev
        real(qp), parameter :: big = 2.0_qp**256, small = 2.0_qp**(-256)
        integer(i8) :: n, nmax, start
        integer :: lev, j, k, len, mm

        good = .false.
        val = 0
        er = 0
        nmax = ishft(int(n0, i8), levels - 1) + win
        p1 = 1
        q1 = 0
        pp = poly(a, na, 0.0_qp)
        qq = 1
        lev = 0
        start = n0
        do n = 1, nmax
            an = poly(a, na, real(n, qp))
            bn = poly(b, nb, real(n, qp))
            pn = an*pp + bn*p1
            qn = an*qq + bn*q1
            p1 = pp
            q1 = qq
            pp = pn
            qq = qn
            m = max(abs(pp), abs(qq))
            if (m /= m .or. m > huge(m)) return
            if (m > big) then
                pp = pp*small; qq = qq*small; p1 = p1*small; q1 = q1*small
            else if (m /= 0 .and. m < small) then
                pp = pp*big; qq = qq*big; p1 = p1*big; q1 = q1*big
            end if
            if (lev < levels .and. n >= start) then
                if (qq == 0) return
                x = pp/qq
                if (x /= x .or. abs(x) > huge(x)) return
                w(int(n - start), lev) = x
                if (n == start + win) then
                    lev = lev + 1
                    start = ishft(int(n0, i8), lev)
                end if
            end if
        end do
        do j = 0, levels - 1
            do len = win + 1, 2, -1
                do k = 0, len - 2
                    w(k, j) = (w(k, j) + w(k + 1, j))/2
                end do
            end do
            e(j) = w(0, j)
        end do
        diag = e(0)
        prev = e(0)
        pw = 1
        do mm = 1, levels - 1
            pw = pw*2
            do j = levels - 1, mm, -1
                e(j) = (pw*e(j) - e(j - 1))/(pw - 1)
            end do
            prev = diag
            diag = e(mm)
        end do
        val = diag
        er = abs(diag - prev)
        good = .true.
    end subroutine

    real(qp) function constant(name, good)
        character(len=*), intent(in) :: name
        logical, intent(out) :: good
        real(qp) :: pi, sm, mq
        integer :: k
        integer, parameter :: mz = 2000
        good = .true.
        pi = 4*atan(1.0_qp)
        select case (name)
        case ('e')
            constant = exp(1.0_qp)
        case ('pi')
            constant = pi
        case ('zeta2')
            constant = pi*pi/6
        case ('ln2')
            constant = log(2.0_qp)
        case ('zeta3')
            ! Σ_{k<M} 1/k³ + 1/(2M²) + 1/(2M³) + 1/(4M⁴) − 1/(12M⁶) + 1/(12M⁸)
            sm = 0
            do k = mz - 1, 1, -1
                sm = sm + 1/real(k, qp)**3
            end do
            mq = real(mz, qp)
            constant = sm + 1/(2*mq**2) + 1/(2*mq**3) + 1/(4*mq**4) - 1/(12*mq**6) + 1/(12*mq**8)
        case default
            constant = 0
            good = .false.
        end select
    end function

    real(qp) function ndigits(x, y)
        real(qp), intent(in) :: x, y
        real(qp) :: d
        d = abs(x - y)
        if (d == 0) then
            ndigits = 36
        else
            ndigits = min(36.0_qp, -log10(d/max(abs(y), 1.0e-30_qp)))
        end if
    end function

end program cfverify
