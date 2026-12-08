onClipEvent(enterFrame){
   runcheck = false;
   thisurl = _url;
   okurl1 = "www.addictinggames.com";
   okurl2 = "www.addictinggames.net";
   if(runcheck)
   {
      if(!(thisurl.indexOf(okurl1) != -1 || thisurl.indexOf(okurl2) != -1))
      {
         gotoAndStop(120);
      }
   }
   percent = _parent.getBytesLoaded() / _parent.getBytesTotal() * 100;
   percentr = "Preloading Game ... " + Math.floor(percent) + "%";
   i = 1;
   while(i <= 10)
   {
      if(_currentframe == 21 + 6 * i && Math.floor(percent) >= i * 10)
      {
         play();
      }
      i++;
   }
}
