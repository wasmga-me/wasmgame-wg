class it.gotoandplay.smartfoxserver.ObjectSerializer
{
   var ascTab;
   var ascTabRev;
   var debug;
   var eof;
   var hexTable;
   var tabs;
   var xmlStr;
   static var __instance;
   function ObjectSerializer()
   {
      this.init();
   }
   static function getInstance()
   {
      if(__instance == null)
      {
         __instance = new it.gotoandplay.smartfoxserver.ObjectSerializer();
      }
      return __instance;
   }
   function init()
   {
      this.tabs = "\t\t\t\t\t\t\t\t\t\t";
      this.xmlStr = "";
      this.debug = false;
      this.eof = "";
      this.ascTab = [];
      this.ascTab[">"] = "&gt;";
      this.ascTab["<"] = "&lt;";
      this.ascTab["&"] = "&amp;";
      this.ascTab["\'"] = "&apos;";
      this.ascTab["\""] = "&quot;";
      this.ascTabRev = [];
      this.ascTabRev["&gt;"] = ">";
      this.ascTabRev["&lt;"] = "<";
      this.ascTabRev["&amp;"] = "&";
      this.ascTabRev["&apos;"] = "\'";
      this.ascTabRev["&quot;"] = "\"";
      var _loc2_ = 127;
      while(_loc2_ <= 255)
      {
         this.ascTab[_loc2_] = "&#x" + _loc2_.toString(16) + ";";
         this.ascTabRev["&#x" + _loc2_.toString(16) + ";"] = chr(_loc2_);
         _loc2_ = _loc2_ + 1;
      }
      this.hexTable = new Array();
      this.hexTable["0"] = 0;
      this.hexTable["1"] = 1;
      this.hexTable["2"] = 2;
      this.hexTable["3"] = 3;
      this.hexTable["4"] = 4;
      this.hexTable["5"] = 5;
      this.hexTable["6"] = 6;
      this.hexTable["7"] = 7;
      this.hexTable["8"] = 8;
      this.hexTable["9"] = 9;
      this.hexTable.A = 10;
      this.hexTable.B = 11;
      this.hexTable.C = 12;
      this.hexTable.D = 13;
      this.hexTable.E = 14;
      this.hexTable.F = 15;
   }
   function serialize(obj)
   {
      var _loc2_ = {};
      _loc2_.xmlStr = "";
      if(this.debug)
      {
         this.eof = "\n";
      }
      this.obj2xml(_loc2_,obj,0,"");
      return _loc2_.xmlStr;
   }
   function obj2xml(envelope, obj, lev, objn)
   {
      var _loc8_;
      if(lev == 0)
      {
         envelope.xmlStr += "<dataObj>" + this.eof;
      }
      else
      {
         if(this.debug)
         {
            envelope.xmlStr += this.tabs.substr(0,lev);
         }
         _loc8_ = !(obj instanceof Array) ? "o" : "a";
         envelope.xmlStr += "<obj t=\'" + _loc8_ + "\' o=\'" + objn + "\'>" + this.eof;
      }
      var _loc2_;
      var _loc3_;
      for(var _loc7_ in obj)
      {
         _loc2_ = typeof obj[_loc7_];
         _loc3_ = obj[_loc7_];
         if(_loc2_ == "boolean" || _loc2_ == "number" || _loc2_ == "string" || _loc2_ == "null")
         {
            if(_loc2_ == "boolean")
            {
               _loc3_ = Number(_loc3_);
            }
            else if(_loc2_ == "null")
            {
               _loc2_ = "x";
               _loc3_ = "";
            }
            else if(_loc2_ == "string")
            {
               _loc3_ = this.encodeEntities(_loc3_);
            }
            if(this.debug)
            {
               envelope.xmlStr += this.tabs.substr(0,lev + 1);
            }
            envelope.xmlStr += "<var n=\'" + _loc7_ + "\' t=\'" + _loc2_.substr(0,1) + "\'>" + _loc3_ + "</var>" + this.eof;
         }
         else if(_loc2_ == "object")
         {
            this.obj2xml(envelope,_loc3_,lev + 1,_loc7_);
            if(this.debug)
            {
               envelope.xmlStr += this.tabs.substr(0,lev + 1);
            }
            envelope.xmlStr += "</obj>" + this.eof;
         }
      }
      if(lev == 0)
      {
         envelope.xmlStr += "</dataObj>" + this.eof;
      }
   }
   function deserialize(xmlObj)
   {
      var _loc3_ = new XML(xmlObj);
      _loc3_.ignoreWhite = true;
      var _loc2_ = new Object();
      this.xml2obj(_loc3_,_loc2_);
      return _loc2_;
   }
   function xml2obj(xmlNode, currObj)
   {
      var _loc2_ = 0;
      var _loc3_ = xmlNode.firstChild;
      var _loc7_;
      var _loc8_;
      var _loc5_;
      var _loc9_;
      var _loc4_;
      while(_loc3_.childNodes[_loc2_])
      {
         if(_loc3_.childNodes[_loc2_].nodeName == "obj")
         {
            _loc7_ = _loc3_.childNodes[_loc2_].attributes.o;
            _loc8_ = _loc3_.childNodes[_loc2_].attributes.t;
            if(_loc8_ == "a")
            {
               currObj[_loc7_] = [];
            }
            else if(_loc8_ == "o")
            {
               currObj[_loc7_] = {};
            }
            this.xml2obj(new XML(_loc3_.childNodes[_loc2_]),currObj[_loc7_]);
         }
         else
         {
            _loc7_ = _loc3_.childNodes[_loc2_].attributes.n;
            _loc5_ = _loc3_.childNodes[_loc2_].attributes.t;
            _loc9_ = _loc3_.childNodes[_loc2_].firstChild.nodeValue;
            if(_loc5_ == "b")
            {
               _loc4_ = Boolean;
            }
            else if(_loc5_ == "n")
            {
               _loc4_ = Number;
            }
            else if(_loc5_ == "s")
            {
               _loc4_ = String;
            }
            else if(_loc5_ == "x")
            {
               _loc4_ = function(n)
               {
                  return null;
               };
            }
            currObj[_loc7_] = _loc4_(_loc9_);
            if(_loc4_ == String)
            {
               currObj[_loc7_] = this.decodeEntities(currObj[_loc7_]);
            }
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function encodeEntities(st)
   {
      var _loc5_ = "";
      var _loc4_ = 0;
      var _loc3_;
      var _loc2_;
      while(_loc4_ < st.length)
      {
         _loc3_ = st.charAt(_loc4_);
         _loc2_ = st.charCodeAt(_loc4_);
         if(_loc2_ == 9 || _loc2_ == 10 || _loc2_ == 13)
         {
            _loc5_ += _loc3_;
         }
         else if(_loc2_ >= 32 && _loc2_ <= 126)
         {
            if(this.ascTab[_loc3_] != undefined)
            {
               _loc5_ += this.ascTab[_loc3_];
            }
            else
            {
               _loc5_ += _loc3_;
            }
         }
         else if(_loc2_ > 126 && _loc2_ <= 255)
         {
            _loc5_ += this.ascTab[_loc2_];
         }
         else if(_loc2_ > 255)
         {
            _loc5_ += "&#x" + _loc2_.toString(16) + ";";
         }
         _loc4_ = _loc4_ + 1;
      }
      return _loc5_;
   }
   function decodeEntities(st)
   {
      var _loc7_;
      var _loc5_;
      var _loc4_;
      var _loc3_;
      var _loc8_;
      var _loc2_ = 0;
      _loc7_ = "";
      while(_loc2_ < st.length)
      {
         _loc5_ = st.charAt(_loc2_);
         if(_loc5_ == "&")
         {
            _loc4_ = _loc5_;
            do
            {
               _loc2_ = _loc2_ + 1;
               _loc3_ = st.charAt(_loc2_);
               _loc4_ += _loc3_;
            }
            while(_loc3_ != ";");
            _loc8_ = this.ascTabRev[_loc4_];
            if(_loc8_ != undefined)
            {
               _loc7_ += _loc8_;
            }
            else
            {
               _loc7_ += String.fromCharCode(this.getCharCode(_loc4_));
            }
         }
         else
         {
            _loc7_ += _loc5_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return _loc7_;
   }
   function getCharCode(ent)
   {
      var _loc1_ = ent.substr(3,ent.length);
      _loc1_ = _loc1_.substr(0,_loc1_.length - 1);
      return Number("0x" + _loc1_);
   }
}
