package tgh
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.events.IOErrorEvent;
   import flash.net.URLLoader;
   import flash.net.URLRequest;
   import flash.net.URLRequestMethod;
   import flash.system.Security;
   import flash.xml.*;
   
   public class TGHServices
   {
      
      private static var _uid:int;
      
      private static var _lvlXML:XML;
      
      private static var sub_mc:MovieClip;
      
      private static var _main:Object;
      
      private static var lvlTitle:String = "";
      
      public function TGHServices()
      {
         super();
      }
      
      public static function onIOError(param1:IOErrorEvent) : *
      {
         trace("ERROR");
         _main.ShowMessage("Sorry","\nThere was an error submitting your level :(  \n\nIf this problem persists please let me know by right clicking and pressing \"Contact Author\".");
      }
      
      public static function SaveLevel(param1:XML) : *
      {
         var _loc2_:URLLoader = null;
         var _loc3_:URLRequest = null;
         _loc2_ = new URLLoader();
         _loc3_ = new URLRequest("http://levels.thegamehomepage.com/swfcoms/SaveLevel.php");
         _loc3_.contentType = "text/xml";
         _loc3_.data = param1.toXMLString();
         _loc3_.method = URLRequestMethod.POST;
         _loc2_.load(_loc3_);
         _loc2_.addEventListener(Event.COMPLETE,onComplete,false,0,true);
         _loc2_.addEventListener(IOErrorEvent.IO_ERROR,onIOError,false,0,true);
      }
      
      public static function GetLevel(param1:int) : *
      {
         var _loc2_:URLLoader = null;
         var _loc3_:XML = null;
         _loc2_ = new URLLoader();
         _loc3_ = new XML();
         _loc2_.addEventListener(Event.COMPLETE,LoadedXML);
         _loc2_.load(new URLRequest("http://levels.thegamehomepage.com/swfcoms/GetLevel.php?lid=" + param1));
      }
      
      public static function LoadedXML(param1:Event) : void
      {
         _lvlXML = new XML(param1.target.data);
         _main.CustomLevelLoaded(_lvlXML);
      }
      
      public static function init(param1:Object) : *
      {
         _main = param1;
         _uid = 0;
         Security.allowDomain("thegamehomepage.com");
         Security.loadPolicyFile("http://levels.thegamehomepage.com/crossdomain.xml");
      }
      
      public static function onComplete(param1:Event) : *
      {
         trace("COMPLETE");
         _main.CustomLevelSaved(param1.target.data);
      }
   }
}

