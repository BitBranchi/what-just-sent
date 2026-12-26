const noticeOverlay = document.getElementById('notice-overlay');
const noticeClose = document.getElementById('notice-close');

noticeClose.addEventListener('click', () => {
  noticeOverlay.classList.add('is-hidden');
  noticeOverlay.setAttribute('aria-hidden', 'true');
});
