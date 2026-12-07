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
   
   [Embed(source="/_assets/assets.swf", symbol="symbol366")]
   public dynamic class lvlfailed_mc extends MovieClip
   {
      
      public var walkthroughbtn:SimpleButton;
      
      public var lsbtn:SimpleButton;
      
      public var mgbtn:SimpleButton;
      
      public var retrybtn:SimpleButton;
      
      public function lvlfailed_mc()
      {
         super();
         addFrameScript(0,frame1);
      }
      
      internal function frame1() : *
      {
         if(MovieClip(root).sfxOn)
         {
            MovieClip(root).s_fail.play();
         }
         stop();
      }
   }
}

