import terminal from '@eziapp-org/bridge/terminal';

const API_BASE_URL = 'http://localhost:3000/api/v1';

interface Product {
  product_id: string;
  name: string;
  price: number;
  original_price: number;
  currency: string;
  url: string;
  image_url: string;
  shop_name: string;
  shop_type: string;
  comment_count: number;
  crawl_time: string;
}

interface ApiResponse<T> {
  success: boolean;
  message?: string;
  data?: T;
}

interface SearchResponseData {
  keyword: string;
  page: number;
  total_pages: number;
  products: Product[];
  total_count: number;
}

interface CookieStatus {
  has_cookies: boolean;
  cookie_count: number;
  domains: string[];
}

let allProducts: Product[] = [];
let currentPage = 1;
const itemsPerPage = 12;
let isSearching = false;

function $(selector: string): HTMLElement | null {
  return document.querySelector(selector);
}

function showToast(message: string, type: 'success' | 'error' = 'success'): void {
  const toast = $('#toast') as HTMLElement;
  const toastMessage = $('#toast-message') as HTMLElement;
  
  toast.className = 'toast';
  toast.classList.add(type);
  toastMessage.textContent = message;
  
  toast.classList.remove('hidden');
  
  setTimeout(() => {
    toast.classList.add('hidden');
  }, 3000);
}

async function apiRequest<T>(
  endpoint: string,
  options: RequestInit = {}
): Promise<ApiResponse<T>> {
  try {
    const response = await fetch(`${API_BASE_URL}${endpoint}`, {
      headers: {
        'Content-Type': 'application/json',
      },
      ...options,
    });
    
    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`);
    }
    
    return await response.json() as ApiResponse<T>;
  } catch (error) {
    terminal.error('API request failed:', error);
    return {
      success: false,
      message: error instanceof Error ? error.message : 'Unknown error',
    };
  }
}

async function checkHealth(): Promise<boolean> {
  try {
    const response = await apiRequest<never>('/health');
    return response.success;
  } catch {
    return false;
  }
}

async function checkCookieStatus(): Promise<CookieStatus | null> {
  const response = await apiRequest<CookieStatus>('/cookies');
  if (response.success && response.data) {
    return response.data;
  }
  return null;
}

function updateCookieUI(status: CookieStatus | null): void {
  const cookieStatus = $('#cookie-status') as HTMLElement;
  const indicator = cookieStatus.querySelector('.status-indicator') as HTMLElement;
  const text = cookieStatus.querySelector('span:last-child') as HTMLElement;
  
  if (status && status.has_cookies) {
    cookieStatus.classList.remove('hidden');
    indicator.className = 'status-indicator status-active';
    text.textContent = `Cookie 已配置 (${status.cookie_count} 个)`;
  } else {
    cookieStatus.classList.add('hidden');
  }
}

async function searchProducts(keyword: string, pages: number): Promise<void> {
  if (isSearching) return;
  
  isSearching = true;
  const searchBtn = $('#search-btn') as HTMLButtonElement;
  const loadingSection = $('#loading-section') as HTMLElement;
  const resultsSection = $('#results-section') as HTMLElement;
  const resultsGrid = $('#results-grid') as HTMLElement;
  
  searchBtn.disabled = true;
  searchBtn.innerHTML = `
    <div class="spinner" style="width: 18px; height: 18px; border-width: 2px;"></div>
    <span>搜索中...</span>
  `;
  
  loadingSection.classList.add('active');
  resultsSection.classList.add('hidden');
  
  try {
    terminal.log(`Searching: ${keyword}, pages: ${pages}`);
    
    const response = await apiRequest<SearchResponseData>('/search', {
      method: 'POST',
      body: JSON.stringify({
        keyword,
        pages,
      }),
    });
    
    if (response.success && response.data) {
      allProducts = response.data.products;
      currentPage = 1;
      
      if (allProducts.length > 0) {
        renderProducts();
        updatePaginationUI();
        resultsSection.classList.remove('hidden');
        showToast(`找到 ${allProducts.length} 个商品`);
        terminal.log(`Found ${allProducts.length} products`);
      } else {
        resultsGrid.innerHTML = `
          <div class="empty-state">
            <svg class="empty-icon" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M21 21L16.65 16.65M19 11C19 15.4183 15.4183 19 11 19C6.58172 19 3 15.4183 3 11C3 6.58172 6.58172 3 11 3C15.4183 3 19 6.58172 19 11Z" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>
            </svg>
            <h3>未找到商品</h3>
            <p>请尝试其他关键词，或检查网络连接</p>
          </div>
        `;
        resultsSection.classList.remove('hidden');
        showToast('未找到商品', 'error');
      }
    } else {
      throw new Error(response.message || '搜索失败');
    }
  } catch (error) {
    terminal.error('Search failed:', error);
    showToast(error instanceof Error ? error.message : '搜索失败，请检查后端服务是否启动', 'error');
    
    resultsGrid.innerHTML = `
      <div class="empty-state">
        <svg class="empty-icon" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M12 9V13M12 17H12.01M22 12C22 17.5228 17.5228 22 12 22C6.47715 22 2 17.5228 2 12C2 6.47715 6.47715 2 12 2C17.5228 2 22 6.47715 22 12Z" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
        <h3>连接失败</h3>
        <p>无法连接到后端服务，请确保后端服务已启动 (端口 3000)</p>
      </div>
    `;
    resultsSection.classList.remove('hidden');
  } finally {
    loadingSection.classList.remove('active');
    searchBtn.disabled = false;
    searchBtn.innerHTML = `
      <svg class="btn-icon" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path d="M21 21L15 15M17 10C17 13.866 13.866 17 10 17C6.13401 17 3 13.866 3 10C3 6.13401 6.13401 3 10 3C13.866 3 17 6.13401 17 10Z" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
      <span>搜索</span>
    `;
    isSearching = false;
  }
}

function renderProducts(): void {
  const resultsGrid = $('#results-grid') as HTMLElement;
  const resultsCount = $('#results-count') as HTMLElement;
  
  const startIndex = (currentPage - 1) * itemsPerPage;
  const endIndex = startIndex + itemsPerPage;
  const pageProducts = allProducts.slice(startIndex, endIndex);
  
  if (pageProducts.length === 0) {
    resultsGrid.innerHTML = `
      <div class="empty-state">
        <svg class="empty-icon" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M21 21L16.65 16.65M19 11C19 15.4183 15.4183 19 11 19C6.58172 19 3 15.4183 3 11C3 6.58172 6.58172 3 11 3C15.4183 3 19 6.58172 19 11Z" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>
        </svg>
        <h3>暂无数据</h3>
        <p>输入关键词开始搜索京东商品</p>
      </div>
    `;
    return;
  }
  
  resultsCount.textContent = `共 ${allProducts.length} 件商品`;
  
  resultsGrid.innerHTML = pageProducts.map(product => `
    <div class="product-card" data-url="${product.url}">
      <div class="product-image-container">
        ${product.image_url ? `
          <img class="product-image" src="${product.image_url}" alt="${product.name}" loading="lazy" onerror="this.parentElement.innerHTML='<svg class=\\'product-image-placeholder\\' viewBox=\\'0 0 24 24\\' fill=\\'none\\' xmlns=\\'http://www.w3.org/2000/svg\\'><path d=\\'M21 19V5C21 3.89543 20.1046 3 19 3H5C3.89543 3 3 3.89543 3 5V19C3 20.1046 3.89543 21 5 21H19C20.1046 21 21 20.1046 21 19Z\\' stroke=\\'currentColor\\' stroke-width=\\'2\\'/><path d=\\'M8.5 10.5C9.60457 10.5 10.5 9.60457 10.5 8.5C10.5 7.39543 9.60457 6.5 8.5 6.5C7.39543 6.5 6.5 7.39543 6.5 8.5C6.5 9.60457 7.39543 10.5 8.5 10.5Z\\' fill=\\'currentColor\\'/><path d=\\'M21 15L16 10L5 21\\' stroke=\\'currentColor\\' stroke-width=\\'2\\'/></svg>'">
        ` : `
          <svg class="product-image-placeholder" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
            <path d="M21 19V5C21 3.89543 20.1046 3 19 3H5C3.89543 3 3 3.89543 3 5V19C3 20.1046 3.89543 21 5 21H19C20.1046 21 21 20.1046 21 19Z" stroke="currentColor" stroke-width="2"/>
            <path d="M8.5 10.5C9.60457 10.5 10.5 9.60457 10.5 8.5C10.5 7.39543 9.60457 6.5 8.5 6.5C7.39543 6.5 6.5 7.39543 6.5 8.5C6.5 9.60457 7.39543 10.5 8.5 10.5Z" fill="currentColor"/>
            <path d="M21 15L16 10L5 21" stroke="currentColor" stroke-width="2"/>
          </svg>
        `}
      </div>
      <div class="product-info">
        <h3 class="product-title">${escapeHtml(product.name)}</h3>
        <div class="product-price-row">
          <span class="product-price">${product.currency}${product.price > 0 ? product.price.toFixed(2) : '暂无'}</span>
          ${product.original_price > 0 && product.original_price !== product.price ? `
            <span class="product-original-price">${product.currency}${product.original_price.toFixed(2)}</span>
          ` : ''}
        </div>
        ${product.shop_name ? `
          <div class="product-shop">
            <svg class="shop-icon" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M3 9L12 2L21 9V20C21 20.5304 20.7893 21.0391 20.4142 21.4142C20.0391 21.7893 19.5304 22 19 22H5C4.46957 22 3.96086 21.7893 3.58579 21.4142C3.21071 21.0391 3 20.5304 3 20V9Z" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
              <path d="M9 22V12H15V22" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
            <span>${escapeHtml(product.shop_name)}</span>
          </div>
        ` : ''}
      </div>
    </div>
  `).join('');
  
  resultsGrid.querySelectorAll('.product-card').forEach(card => {
    card.addEventListener('click', () => {
      const url = card.getAttribute('data-url');
      if (url) {
        window.open(url, '_blank');
      }
    });
  });
}

function updatePaginationUI(): void {
  const prevBtn = $('#prev-page-btn') as HTMLButtonElement;
  const nextBtn = $('#next-page-btn') as HTMLButtonElement;
  const pageInfo = $('#page-info') as HTMLElement;
  const resultsActions = $('#results-actions') as HTMLElement;
  
  const totalPages = Math.ceil(allProducts.length / itemsPerPage);
  
  if (totalPages <= 1) {
    resultsActions.classList.add('hidden');
    return;
  }
  
  resultsActions.classList.remove('hidden');
  
  pageInfo.textContent = `第 ${currentPage} / ${totalPages} 页`;
  prevBtn.disabled = currentPage <= 1;
  nextBtn.disabled = currentPage >= totalPages;
}

function goToPage(page: number): void {
  const totalPages = Math.ceil(allProducts.length / itemsPerPage);
  
  if (page < 1 || page > totalPages) return;
  
  currentPage = page;
  renderProducts();
  updatePaginationUI();
}

function escapeHtml(text: string): string {
  const div = document.createElement('div');
  div.textContent = text;
  return div.innerHTML;
}

function openCookieModal(): void {
  const modal = $('#cookie-modal') as HTMLElement;
  modal.classList.remove('hidden');
}

function closeCookieModal(): void {
  const modal = $('#cookie-modal') as HTMLElement;
  modal.classList.add('hidden');
}

async function saveCookies(): Promise<void> {
  const cookieInput = $('#cookie-input') as HTMLTextAreaElement;
  const cookieJson = cookieInput.value.trim();
  
  if (!cookieJson) {
    showToast('请输入 Cookie JSON', 'error');
    return;
  }
  
  try {
    JSON.parse(cookieJson);
  } catch {
    showToast('JSON 格式无效', 'error');
    return;
  }
  
  terminal.log('Saving cookies...');
  
  const response = await apiRequest<never>('/cookies', {
    method: 'POST',
    body: JSON.stringify({
      cookies_json: cookieJson,
    }),
  });
  
  if (response.success) {
    showToast('Cookie 保存成功');
    closeCookieModal();
    cookieInput.value = '';
    
    const status = await checkCookieStatus();
    updateCookieUI(status);
    terminal.log('Cookies saved successfully');
  } else {
    showToast(response.message || '保存失败', 'error');
  }
}

async function clearCookies(): Promise<void> {
  const confirmed = confirm('确定要清除所有已保存的 Cookie 吗？');
  if (!confirmed) return;
  
  terminal.log('Clearing cookies...');
  
  const response = await apiRequest<never>('/cookies', {
    method: 'DELETE',
  });
  
  if (response.success) {
    showToast('Cookie 已清除');
    closeCookieModal();
    
    const status = await checkCookieStatus();
    updateCookieUI(status);
    terminal.log('Cookies cleared');
  } else {
    showToast(response.message || '清除失败', 'error');
  }
}

function initEventListeners(): void {
  const searchBtn = $('#search-btn') as HTMLButtonElement;
  const searchInput = $('#search-keyword') as HTMLInputElement;
  const pageCount = $('#page-count') as HTMLSelectElement;
  
  const performSearch = () => {
    const keyword = searchInput.value.trim();
    const pages = parseInt(pageCount.value, 10);
    
    if (!keyword) {
      showToast('请输入搜索关键词', 'error');
      searchInput.focus();
      return;
    }
    
    searchProducts(keyword, pages);
  };
  
  searchBtn.addEventListener('click', performSearch);
  searchInput.addEventListener('keypress', (e: KeyboardEvent) => {
    if (e.key === 'Enter') {
      performSearch();
    }
  });
  
  const cookieBtn = $('#cookie-btn') as HTMLButtonElement;
  const closeModalBtn = $('#close-modal-btn') as HTMLButtonElement;
  const cancelModalBtn = $('#cancel-modal-btn') as HTMLButtonElement;
  const saveCookieBtn = $('#save-cookie-btn') as HTMLButtonElement;
  const clearCookiesBtn = $('#clear-cookies-btn') as HTMLButtonElement;
  const cookieModal = $('#cookie-modal') as HTMLElement;
  
  cookieBtn.addEventListener('click', openCookieModal);
  closeModalBtn.addEventListener('click', closeCookieModal);
  cancelModalBtn.addEventListener('click', closeCookieModal);
  saveCookieBtn.addEventListener('click', saveCookies);
  clearCookiesBtn.addEventListener('click', clearCookies);
  
  cookieModal.addEventListener('click', (e: MouseEvent) => {
    if (e.target === cookieModal) {
      closeCookieModal();
    }
  });
  
  document.addEventListener('keydown', (e: KeyboardEvent) => {
    if (e.key === 'Escape') {
      closeCookieModal();
    }
  });
  
  const prevBtn = $('#prev-page-btn') as HTMLButtonElement;
  const nextBtn = $('#next-page-btn') as HTMLButtonElement;
  
  prevBtn.addEventListener('click', () => goToPage(currentPage - 1));
  nextBtn.addEventListener('click', () => goToPage(currentPage + 1));
}

async function initApp(): Promise<void> {
  terminal.log('京东商品搜索爬虫 - 初始化中...');
  
  initEventListeners();
  
  const healthOk = await checkHealth();
  if (!healthOk) {
    terminal.warn('后端服务未启动，请先运行后端服务');
  }
  
  const cookieStatus = await checkCookieStatus();
  updateCookieUI(cookieStatus);
  
  const searchInput = $('#search-keyword') as HTMLInputElement;
  searchInput.focus();
  
  terminal.log('初始化完成');
}

initApp();
