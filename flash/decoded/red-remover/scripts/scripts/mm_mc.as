package
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol328")]
   public dynamic class mm_mc extends MovieClip
   {
      
      public var lebtn:SimpleButton;
      
      public var incompetech_btn:SimpleButton;
      
      public var mgbtn:SimpleButton;
      
      public var link_btn:SimpleButton;
      
      public var playbtn:SimpleButton;
      
      public var aboutbtn:SimpleButton;
      
      public var contact_btn:SimpleButton;
      
      public var atysbtn:SimpleButton;
      
      public var mmbtn:SimpleButton;
      
      public var tghbtn:SimpleButton;
      
      public function mm_mc()
      {
         super();
         addFrameScript(0,frame1,1,frame2);
      }
      
      public function mmPressed(param1:*) : *
      {
         gotoAndStop(1);
      }
      
      internal function frame1() : *
      {
         aboutbtn.addEventListener(MouseEvent.CLICK,aboutPressed);
         stop();
      }
      
      internal function frame2() : *
      {
         mmbtn.addEventListener(MouseEvent.CLICK,mmPressed);
         stop();
      }
      
      public function aboutPressed(param1:*) : *
      {
         gotoAndStop(2);
      }
   }
}

