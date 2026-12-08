package
{
   import flash.display.MovieClip;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol341")]
   public dynamic class bg_mc extends MovieClip
   {
      
      public var lvltxt:TextField;
      
      public var toplefttxt:TextField;
      
      public var bg:MovieClip;
      
      public function bg_mc()
      {
         super();
         addFrameScript(0,frame1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

