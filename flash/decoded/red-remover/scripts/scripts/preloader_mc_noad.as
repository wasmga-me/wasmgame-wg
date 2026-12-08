package
{
   import adobe.utils.*;
   import flash.accessibility.*;
   import flash.display.*;
   import flash.errors.*;
   import flash.events.*;
   import flash.external.*;
   import flash.filters.*;
   import flash.geom.*;
   import flash.media.*;
   import flash.net.*;
   import flash.printing.*;
   import flash.system.*;
   import flash.text.*;
   import flash.ui.*;
   import flash.utils.*;
   import flash.xml.*;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol16")]
   public dynamic class preloader_mc_noad extends MovieClip
   {
      
      public var pcLoaded:Number;
      
      public var barpc:int;
      
      public var dif:Number;
      
      public var playBtn:SimpleButton;
      
      public var tghbar:MovieClip;
      
      public var tghBtn:SimpleButton;
      
      public function preloader_mc_noad()
      {
         super();
         addFrameScript(0,frame1,1,frame2,2,frame3,20,frame21,70,frame71);
      }
      
      internal function frame71() : *
      {
         stop();
      }
      
      public function tghButtonClickHandler(param1:Event) : void
      {
         navigateToURL(new URLRequest("http://www.thegamehomepage.com"),"_blank");
      }
      
      public function playButtonClickHandler(param1:Event) : void
      {
         tghBtn.removeEventListener(MouseEvent.CLICK,tghButtonClickHandler,false);
         playBtn.removeEventListener(MouseEvent.CLICK,playButtonClickHandler,false);
         MovieClip(root).EndPreloader();
      }
      
      internal function frame3() : *
      {
         gotoAndPlay(2);
      }
      
      internal function frame1() : *
      {
         barpc = 0;
         pcLoaded = 0;
         dif = 0;
         tghBtn.addEventListener(MouseEvent.CLICK,tghButtonClickHandler,false,0,true);
      }
      
      internal function frame21() : *
      {
         playBtn.addEventListener(MouseEvent.CLICK,playButtonClickHandler,false,0,true);
      }
      
      internal function frame2() : *
      {
         pcLoaded = loaderInfo.bytesLoaded / loaderInfo.bytesTotal * 100;
         barpc = pcLoaded;
         if(barpc != 100)
         {
            tghbar.scaleX = barpc / 100;
         }
         else
         {
            gotoAndPlay("loaded");
         }
      }
   }
}

