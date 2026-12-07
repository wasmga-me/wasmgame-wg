package
{
   import CPMStar.*;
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
   
   [Embed(source="/_assets/assets.swf", symbol="symbol20")]
   public dynamic class preloader_mc extends MovieClip
   {
      
      public var pcLoaded:Number;
      
      public var ad:DisplayObject;
      
      public var jump:Number;
      
      public var cnt:int;
      
      public var barpc:Number;
      
      public var dif:Number;
      
      public var playBtn:SimpleButton;
      
      public var adBox:MovieClip;
      
      public var tghbar:MovieClip;
      
      public var CPMStarSubPoolID:int;
      
      public var CPMStarPoolID:int;
      
      public var tghBtn:SimpleButton;
      
      public function preloader_mc()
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
         cnt = 0;
         barpc = 0;
         pcLoaded = 0;
         dif = 0;
         trace(jump);
         CPMStarPoolID = 1577;
         CPMStarSubPoolID = 20;
         try
         {
            ad = AdLoader.LoadAd(CPMStarPoolID,CPMStarSubPoolID);
            adBox.addChild(ad);
         }
         catch(e:Error)
         {
            trace("Error occurred!");
         }
         tghBtn.addEventListener(MouseEvent.CLICK,tghButtonClickHandler,false,0,true);
      }
      
      internal function frame21() : *
      {
         playBtn.addEventListener(MouseEvent.CLICK,playButtonClickHandler,false,0,true);
      }
      
      internal function frame2() : *
      {
         var _loc2_:int = int(cnt + 1);
         cnt = _loc2_;
         if(cnt > 8)
         {
            stage.frameRate = 40;
            cnt = 0;
         }
         pcLoaded = loaderInfo.bytesLoaded / loaderInfo.bytesTotal * 100;
         dif = pcLoaded - barpc;
         if(dif >= jump)
         {
            barpc += jump;
         }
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

