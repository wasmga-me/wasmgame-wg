class edu.colorado.phet.flashcommon.SimStrings
{
   var status;
   static var SUFFIX = ".xml";
   var mBasename = null;
   var mLocale = null;
   var mDocument = null;
   function SimStrings(basename, locale)
   {
      this.mBasename = basename;
      this.mLocale = locale;
      if(this.mLocale == null)
      {
         this.mLocale = this.getSystemLocale();
      }
      this.mDocument = new XML();
      this.mDocument.ignoreWhite = true;
      this.mDocument.parseXML(_level0.internationalization);
   }
   function §get§(key)
   {
      var _loc4_ = "keyNotFound";
      var _loc5_ = this.mDocument.firstChild.childNodes;
      var _loc3_ = null;
      var _loc2_ = 0;
      while(_loc2_ < _loc5_.length)
      {
         _loc3_ = XMLNode(_loc5_[_loc2_]);
         if(_loc3_.attributes.key == key)
         {
            _loc4_ = _loc3_.attributes.value;
            if(_loc4_ != null)
            {
               break;
            }
         }
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
   function stringExists(key)
   {
      return this["get"](key) != "keyNotFound";
   }
   function getLocale()
   {
      return this.mLocale;
   }
   function setLocale(locale)
   {
      this.mLocale = locale;
      this.load();
   }
   function getBasename()
   {
      return this.mBasename;
   }
   function setBasename(basename)
   {
      this.mBasename = basename;
      this.load();
   }
   function getFilename()
   {
      return this.mBasename + "_" + this.mLocale + SUFFIX;
   }
   function load()
   {
      var _loc4_ = this.getFilename();
      this.mDocument = new XML();
      this.mDocument.ignoreWhite = true;
      this.mDocument.onLoad = function(success)
      {
         var _loc3_ = this.status;
         var _loc2_;
         if(!success)
         {
            trace("Unable to load XML file.");
         }
         else
         {
            if(_loc3_ == 0)
            {
               return undefined;
            }
            trace("XML was loaded successfully, but contains parsing errors.");
            switch(_loc3_)
            {
               case -2:
                  _loc2_ = "A CDATA section was not properly terminated.";
                  break;
               case -3:
                  _loc2_ = "The XML declaration was not properly terminated.";
                  break;
               case -4:
                  _loc2_ = "The DOCTYPE declaration was not properly terminated.";
                  break;
               case -5:
                  _loc2_ = "A comment was not properly terminated.";
                  break;
               case -6:
                  _loc2_ = "An XML element was malformed.";
                  break;
               case -7:
                  _loc2_ = "Out of memory.";
                  break;
               case -8:
                  _loc2_ = "An attribute value was not properly terminated.";
                  break;
               case -9:
                  _loc2_ = "A start-tag was not matched with an end-tag.";
                  break;
               case -10:
                  _loc2_ = "An end-tag was encountered without a matching start-tag.";
                  break;
               default:
                  _loc2_ = "An unknown error has occurred.";
            }
            trace("status: " + _loc3_ + " (" + _loc2_ + ")");
         }
      };
      this.mDocument.load(_loc4_);
   }
   function isLoaded()
   {
      return true;
   }
   function getStatus()
   {
      return this.mDocument.status;
   }
   function getSystemLocale()
   {
      return System.capabilities.language;
   }
}
