! SPDX-License-Identifier: GPL-3.0-or-later
! cfverify.f90: verificador independiente de fracciones continuas (fase 0.6).
!
! Proceso aparte del núcleo: un error en Rust o en Zig no puede «confirmarse a sí mismo».
! Aritmética real(16) (113 bits, ~34 cifras) de la biblioteca de gfortran.
! Las constantes se calculan con fórmulas DISTINTAS de las del kernel Zig:
!   e = exp(1), pi = 4 atan(1), zeta2 = pi^2/6, ln2 = log(2),
!   zeta3 = suma directa de 1/k^3 con corrección de Euler-Maclaurin.
!
! Protocolo (texto, una petición por línea en la entrada estándar):
!   entrada:  CF <na> <a_0 ... a_na-1> <nb> <b_0 ... b_nb-1> <constante> <p> <q> <r> <s>
!   salida:   OK <cifras> <valor>   |   FAIL <motivo>
! que afirma: a(0) + b(1)/(a(1) + b(2)/(a(2) + ...)) = (p + q c)/(r + s c),
! con a(n) = a_0 + a_1 n + ..., b(n) = b_0 + b_1 n + ...
program cfverify
    implicit none
    integer, parameter :: qp = selected_real_kind(33, 4931)
    integer, parameter :: i8 = selected_int_kind(18)
    integer, parameter :: maxc = 16
    integer, parameter :: n0 = 1024, levels = 8, win = 32
    character(len=4) :: tag
    character(len=16) :: cname
    integer :: na, nb, ios, i
    integer(i8) :: a(maxc), b(maxc), p, q, r, s
    real(qp) :: c, v, err, target
    logical :: ok

    do
        read (*, *, iostat=ios) tag, na, (a(i), i=1, min(na, maxc)), nb, &
            (b(i), i=1, min(nb, maxc)), cname, p, q, r, s
        if (ios /= 0) exit
        if (tag /= 'CF' .or. na < 1 .or. nb < 1 .or. na > maxc .or. nb > maxc) then
            write (*, '(A)') 'FAIL peticion no valida'
            cycle
        end if
        c = constant(trim(cname), ok)
        if (.not. ok) then
            write (*, '(A)') 'FAIL constante desconocida'
            cycle
        end if
        call estimate(v, err, ok)
        if (.not. ok) then
            write (*, '(A)') 'FAIL no converge'
            cycle
        end if
        target = (real(p, qp) + real(q, qp)*c)/(real(r, qp) + real(s, qp)*c)
        write (*, '(A,F7.2,1X,ES42.33)') 'OK ', ndigits(v, target), v
        flush (6)
    end do

contains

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
