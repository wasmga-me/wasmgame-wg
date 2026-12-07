package
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol418")]
   public dynamic class loading_level extends MovieClip
   {
      
      public var lvlauthor:TextField;
      
      public var lvltitle:TextField;
      
      public var playbtn:SimpleButton;
      
      public function loading_level()
      {
         super();
         addFrameScript(0,frame1,1,frame2);
      }
      
      internal function frame1() : *
      {
         stop();
      }
      
      internal function frame2() : *
      {
         stop();
      }
   }
}

